//! 複数の範囲

use std::ops::Range;

use num::Bounded;

/// 複数の範囲
pub struct MultiRange<T: Ord, const N: usize> {
    ranges: [T; N],
}
impl<T: Ord, const N: usize> MultiRange<T, N> {
    /// 生成
    ///
    /// # Arguments
    ///
    /// * `ranges` - 範囲の配列
    pub fn new(ranges: [T; N]) -> Self {
        Self { ranges }
    }

    /// 範囲のインデックスの取得
    ///
    /// # Arguments
    ///
    /// * `point` - 点
    pub fn index_of(&self, point: &T) -> usize {
        match self.ranges.binary_search(point) {
            Ok(index) => index,
            Err(index) => index,
        }
    }

    /// 範囲そのものの取得
    ///
    /// # Arguments
    ///
    /// * `point` - 点
    pub fn range_of(&self, point: &T) -> Range<T>
    where
        T: Clone + Bounded,
    {
        match self.ranges.binary_search(point) {
            Ok(index) => {
                let start = self.ranges[index].clone();
                let end = if index == self.ranges.len() {
                    T::max_value()
                } else {
                    self.ranges[index + 1].clone()
                };
                start..end
            }
            Err(index) => {
                let start = if index == 0 {
                    T::min_value()
                } else {
                    self.ranges[index - 1].clone()
                };
                let end = if index == self.ranges.len() {
                    T::max_value()
                } else {
                    self.ranges[index].clone()
                };
                start..end
            }
        }
    }

    /// イテレーター
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.ranges.iter()
    }
}

/// 複数の範囲(Vec)
pub struct MultiRangeVec<T: Ord> {
    ranges: Vec<T>,
}
impl<T: Ord> MultiRangeVec<T> {
    /// 生成
    ///
    /// # Arguments
    ///
    /// * `ranges` - 範囲の配列
    pub fn new(ranges: Vec<T>) -> Self {
        Self { ranges }
    }

    /// 範囲のインデックスの取得
    ///
    /// # Arguments
    ///
    /// * `point` - 点
    pub fn index_of(&self, point: &T) -> usize {
        match self.ranges.binary_search(point) {
            Ok(index) => index,
            Err(index) => index,
        }
    }

    /// 範囲そのものの取得
    ///
    /// # Arguments
    ///
    /// * `point` - 点
    pub fn range_of(&self, point: &T) -> Range<T>
    where
        T: Clone + Bounded,
    {
        match self.ranges.binary_search(point) {
            Ok(index) => {
                let start = self.ranges[index].clone();
                let end = if index == self.ranges.len() {
                    T::max_value()
                } else {
                    self.ranges[index + 1].clone()
                };
                start..end
            }
            Err(index) => {
                let start = if index == 0 {
                    T::min_value()
                } else {
                    self.ranges[index - 1].clone()
                };
                let end = if index == self.ranges.len() {
                    T::max_value()
                } else {
                    self.ranges[index].clone()
                };
                start..end
            }
        }
    }

    /// イテレーター
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.ranges.iter()
    }
}

/// 複数の範囲エラー
#[derive(Debug, thiserror::Error)]
pub enum MultiRangeError {
    /// 不正な長さ
    #[error("Length is invalid")]
    InvalidLength,
}

impl<T: Ord, const N: usize> From<MultiRange<T, N>> for MultiRangeVec<T> {
    fn from(mr: MultiRange<T, N>) -> Self {
        Self {
            ranges: mr.ranges.into(),
        }
    }
}
impl<T: Ord, const N: usize> TryFrom<MultiRangeVec<T>> for MultiRange<T, N> {
    type Error = MultiRangeError;

    fn try_from(mr: MultiRangeVec<T>) -> Result<Self, Self::Error> {
        Ok(Self {
            ranges: mr
                .ranges
                .try_into()
                .map_err(|_| MultiRangeError::InvalidLength)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index_of() {
        let multi_range = MultiRange::new([1, 3, 5, 7, 9]);
        assert_eq!(multi_range.index_of(&0), 0, "[0, 1)");
        assert_eq!(multi_range.index_of(&5), 2, "[5, 7)");
        assert_eq!(multi_range.index_of(&6), 3, "[5, 7)");
        assert_eq!(multi_range.index_of(&10), 5, "[9, 10)");
    }

    #[test]
    fn test_index_of_min() {
        let multi_range = MultiRange::new([i32::MIN, 3, 5, 7, 9]);
        assert_eq!(multi_range.index_of(&i32::MIN), 0, "[i32::MIN, 3)");
    }

    #[test]
    fn test_range_of() {
        let multi_range = MultiRange::new([1, 3, 5, 7, 9]);
        assert_eq!(multi_range.range_of(&0), i32::MIN..1);
        assert_eq!(multi_range.range_of(&5), 5..7);
        assert_eq!(multi_range.range_of(&6), 5..7);
        assert_eq!(multi_range.range_of(&10), 9..i32::MAX);
    }

    #[test]
    fn test_range_of_min() {
        let multi_range = MultiRange::new([i32::MIN, 3, 5, 7, 9]);
        assert_eq!(multi_range.range_of(&i32::MIN), i32::MIN..3);
    }
}
