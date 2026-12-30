//! Map *public type lookup results* back to their declared positions.
//! Never insert world actors. Sorting affects only search cost; aliases
//! resolve to the first declaration, just like a linear scan.
pub struct Catalog<const N: usize> {
    ordered: [(i64, usize); N],
}
impl<const N: usize> Catalog<N> {
    pub fn new(codes: [i64; N]) -> Self {
        let mut ordered = core::array::from_fn(|i| (codes[i], i));
        ordered.sort_unstable();
        Self { ordered }
    }
    pub fn find(&self, key: i64) -> Option<usize> {
        if key == 0 {
            return None;
        }
        let i = self.ordered.partition_point(|&(code, _)| code < key);
        self.ordered
            .get(i)
            .and_then(|&(code, slot)| (code == key).then_some(slot))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equivalent_to_linear_including_absent_and_duplicate_codes() {
        let codes = [19, 0, 1, 53, 97, 19, 0, 8, 11, 5, 42, 3, 5, 42, 0];
        for shift in 0..codes.len() {
            let mut items = codes;
            items.rotate_left(shift);
            let table = Catalog::new(items);
            for k in -1..100 {
                assert_eq!(table.find(k), items.iter().position(|&v| v != 0 && v == k));
            }
        }
        assert_eq!(Catalog::new([0i64; 162]).find(0), None);
        assert_eq!(Catalog::new([]).find(1), None);
    }
}
