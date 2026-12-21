use std::{
    collections::HashMap,
    io::{self, Read, Write},
};

use crate::transactions::PatchHunk;

/// The ranges to replace to turn one content into another. It works on bytes, so
/// neither the encoding nor the line endings matter.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct BinaryPatch {
    hunks: Vec<PatchHunk>,
}

impl BinaryPatch {
    pub(crate) fn between(original: &[u8], projected: &[u8]) -> Self {
        let original = Self::lines(original);
        let projected = Self::lines(projected);
        let mut matches = Vec::new();

        Self::align(&original, &projected, (0, 0), &mut matches);
        matches.push((original.len(), projected.len()));

        let mut offsets = Vec::with_capacity(original.len() + 1);
        let mut offset = 0;

        for line in &original {
            offsets.push(offset);
            offset += line.len();
        }

        offsets.push(offset);

        let mut hunks = Vec::new();
        let (mut before, mut after) = (0, 0);

        for (matched_before, matched_after) in matches {
            if matched_before > before || matched_after > after {
                hunks.push(PatchHunk::new(
                    offsets[before],
                    offsets[matched_before] - offsets[before],
                    projected[after..matched_after].concat(),
                ));
            }

            before = matched_before + 1;
            after = matched_after + 1;
        }

        Self { hunks }
    }

    /// `None` when the patch does not fit `original`.
    pub(crate) fn apply(&self, original: &[u8]) -> Option<Vec<u8>> {
        let mut result = Vec::new();
        let mut copied = 0;

        for hunk in &self.hunks {
            let end = hunk.offset().checked_add(hunk.removed())?;

            if hunk.offset() < copied || end > original.len() {
                return None;
            }

            result.extend_from_slice(&original[copied..hunk.offset()]);
            result.extend_from_slice(hunk.inserted());
            copied = end;
        }

        result.extend_from_slice(&original[copied..]);

        Some(result)
    }

    /// Each hunk is its offset, removed length and inserted length as
    /// little-endian 64-bit integers, followed by the inserted bytes.
    pub(crate) fn write_to(&self, writer: &mut impl Write) -> io::Result<()> {
        for hunk in &self.hunks {
            for number in [hunk.offset(), hunk.removed(), hunk.inserted().len()] {
                writer.write_all(&(number as u64).to_le_bytes())?;
            }

            writer.write_all(hunk.inserted())?;
        }

        Ok(())
    }

    /// Reads a persisted patch without retaining its encoded representation.
    pub(crate) fn read_from(reader: &mut impl Read, length: u64) -> io::Result<Self> {
        let mut hunks = Vec::new();

        Self::read_ranges(reader, length, |reader, offset, removed, inserted| {
            let mut content = Vec::new();

            content
                .try_reserve_exact(inserted)
                .map_err(io::Error::other)?;
            content.resize(inserted, 0);
            reader.read_exact(&mut content)?;

            hunks.push(PatchHunk::new(offset, removed, content));

            Ok(())
        })?;

        Ok(Self { hunks })
    }

    /// Validates the persisted structure without allocating inserted content.
    pub(crate) fn validate_from(reader: &mut impl Read, length: u64) -> io::Result<()> {
        let mut buffer = [0; 8192];

        Self::read_ranges(reader, length, |reader, _, _, inserted| {
            let mut remaining = inserted;

            while remaining != 0 {
                let count = remaining.min(buffer.len());

                reader.read_exact(&mut buffer[..count])?;
                remaining -= count;
            }

            Ok(())
        })
    }

    fn read_ranges<R: Read>(
        reader: &mut R,
        mut remaining: u64,
        mut read_content: impl FnMut(&mut R, usize, usize, usize) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut previous_end = 0;

        while remaining != 0 {
            if remaining < 24 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "incomplete patch range",
                ));
            }

            let mut numbers = [0; 3];

            for number in &mut numbers {
                let mut bytes = [0; 8];

                reader.read_exact(&mut bytes)?;
                *number = usize::try_from(u64::from_le_bytes(bytes)).map_err(|_| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "patch range exceeds platform limits",
                    )
                })?;
            }

            remaining -= 24;

            let [offset, removed, inserted] = numbers;
            let end = offset.checked_add(removed).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "patch range overflow")
            })?;

            if offset < previous_end || inserted as u64 > remaining {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid patch range",
                ));
            }

            read_content(reader, offset, removed, inserted)?;

            previous_end = end;
            remaining -= inserted as u64;
        }

        let mut trailing = [0; 1];

        if reader.read(&mut trailing)? != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unexpected trailing patch data",
            ));
        }

        Ok(())
    }

    fn lines(content: &[u8]) -> Vec<&[u8]> {
        content.split_inclusive(|byte| *byte == b'\n').collect()
    }

    /// Records the pairs of identical lines kept by the patch, in order. Lines
    /// unique on both sides anchor the alignment (patience diff), which keeps
    /// the cost low on large files.
    fn align(
        original: &[&[u8]],
        projected: &[&[u8]],
        start: (usize, usize),
        matches: &mut Vec<(usize, usize)>,
    ) {
        let prefix = original
            .iter()
            .zip(projected)
            .take_while(|(before, after)| before == after)
            .count();

        matches.extend((0..prefix).map(|index| (start.0 + index, start.1 + index)));

        let original = &original[prefix..];
        let projected = &projected[prefix..];
        let start = (start.0 + prefix, start.1 + prefix);
        let suffix = original
            .iter()
            .rev()
            .zip(projected.iter().rev())
            .take_while(|(before, after)| before == after)
            .count();
        let middle = (original.len() - suffix, projected.len() - suffix);
        let anchors = Self::anchors(&original[..middle.0], &projected[..middle.1]);
        let mut previous = (0, 0);

        if !anchors.is_empty() {
            for anchor in anchors.into_iter().chain([middle]) {
                Self::align(
                    &original[previous.0..anchor.0],
                    &projected[previous.1..anchor.1],
                    (start.0 + previous.0, start.1 + previous.1),
                    matches,
                );

                if anchor != middle {
                    matches.push((start.0 + anchor.0, start.1 + anchor.1));
                    previous = (anchor.0 + 1, anchor.1 + 1);
                }
            }
        }

        matches.extend(
            (0..suffix).map(|index| (start.0 + middle.0 + index, start.1 + middle.1 + index)),
        );
    }

    /// The longest increasing sequence of lines appearing once on each side.
    fn anchors(original: &[&[u8]], projected: &[&[u8]]) -> Vec<(usize, usize)> {
        let mut counts: HashMap<&[u8], (usize, usize, usize)> = HashMap::new();

        for line in original {
            counts.entry(line).or_default().0 += 1;
        }

        for (index, line) in projected.iter().enumerate() {
            if let Some(count) = counts.get_mut(line) {
                count.1 += 1;
                count.2 = index;
            }
        }

        let unique: Vec<(usize, usize)> = original
            .iter()
            .enumerate()
            .filter_map(|(index, line)| match counts.get(line) {
                Some(&(1, 1, position)) => Some((index, position)),
                _ => None,
            })
            .collect();
        let mut tails: Vec<usize> = Vec::new();
        let mut previous = vec![None; unique.len()];

        for (index, &(_, position)) in unique.iter().enumerate() {
            let length = tails.partition_point(|&tail| unique[tail].1 < position);

            previous[index] = length.checked_sub(1).map(|shorter| tails[shorter]);

            if length == tails.len() {
                tails.push(index);
            } else {
                tails[length] = index;
            }
        }

        let mut anchors = Vec::new();
        let mut current = tails.last().copied();

        while let Some(index) = current {
            anchors.push(unique[index]);
            current = previous[index];
        }

        anchors.reverse();
        anchors
    }
}
