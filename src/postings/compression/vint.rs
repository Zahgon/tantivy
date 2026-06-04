#[inline]
pub fn compress_sorted<'a>(
    input: &[u32],
    output: &'a mut [u8],
    mut offset: u32,
) -> &'a [u8] {
    panic!("STUB: not implemented");
}
#[inline]
pub(crate) fn compress_unsorted<'a>(input: &[u32], output: &'a mut [u8]) -> &'a [u8] {
    panic!("STUB: not implemented");
}
#[inline]
pub fn uncompress_sorted(
    compressed_data: &[u8],
    output: &mut [u32],
    offset: u32,
) -> usize {
    panic!("STUB: not implemented");
}
#[inline]
pub(crate) fn uncompress_unsorted(
    compressed_data: &[u8],
    output_arr: &mut [u32],
) -> usize {
    panic!("STUB: not implemented");
}
#[inline]
pub(crate) fn uncompress_unsorted_until_end(
    compressed_data: &[u8],
    output_arr: &mut [u32],
) -> usize {
    panic!("STUB: not implemented");
}
