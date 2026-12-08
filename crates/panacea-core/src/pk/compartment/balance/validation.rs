#[inline]
pub(super) fn first_invalid<T: Copy>(values: &[T], valid: impl Fn(T) -> bool) -> Option<usize> {
    // Eight values occupy at most 64 bytes in the native formats.
    // Complete each block eagerly to enable vectorization, then locate
    // the first invalid value in the earliest failing block.
    const BLOCK: usize = 8;
    let (blocks, tail) = values.as_chunks::<BLOCK>();
    for (block_index, block) in blocks.iter().enumerate() {
        let all_valid = block
            .iter()
            .copied()
            .fold(true, |all, value| all & valid(value));
        if !all_valid {
            return block
                .iter()
                .copied()
                .position(|value| !valid(value))
                .map(|index| block_index * BLOCK + index);
        }
    }
    tail.iter()
        .copied()
        .position(|value| !valid(value))
        .map(|index| blocks.len() * BLOCK + index)
}
