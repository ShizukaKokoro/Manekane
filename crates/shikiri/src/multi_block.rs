//! 複数の範囲ブロック

use crate::multi_range::{MultiRange, MultiRangeError, MultiRangeVec};

/// 複数の範囲ブロック
pub struct MultiBlock<T: Ord, U, const N: usize> {
    mr: MultiRange<T, N>,
    blocks: [U; N],
    end: U,
}
impl<T: Ord, U, const N: usize> MultiBlock<T, U, N> {
    /// 生成
    ///
    /// # Arguments
    ///
    /// * `ranges` - 複数の範囲
    /// * `blocks` - 範囲ブロック
    pub fn new(ranges: [T; N], blocks: [U; N], end: U) -> Self {
        Self {
            mr: MultiRange::new(ranges),
            blocks,
            end,
        }
    }

    /// 複数の範囲の取得
    ///
    /// # Returns
    ///
    /// 複数の範囲
    pub fn ranges(&self) -> &MultiRange<T, N> {
        &self.mr
    }

    /// 取得
    ///
    /// # Arguments
    ///
    /// * `point` - 点
    pub fn get(&self, point: T) -> &U {
        let index = self.mr.index_of(point);
        if index < self.blocks.len() {
            &self.blocks[index]
        } else {
            &self.end
        }
    }
}

/// 複数の範囲ブロック(Vec)
pub struct MultiBlockVec<T: Ord, U> {
    mr: MultiRangeVec<T>,
    blocks: Vec<U>,
}
impl<T: Ord, U> MultiBlockVec<T, U> {
    /// 生成
    ///
    /// # Arguments
    ///
    /// * `ranges` - 複数の範囲
    /// * `blocks` - 範囲ブロック
    pub fn new(ranges: Vec<(T, U)>, end: U) -> Self {
        let mut r = Vec::new();
        let mut blocks = Vec::new();
        for (range, block) in ranges {
            r.push(range);
            blocks.push(block);
        }
        blocks.push(end);
        Self {
            mr: MultiRangeVec::new(r),
            blocks,
        }
    }

    /// 複数の範囲の取得
    ///
    /// # Returns
    ///
    /// 複数の範囲
    pub fn ranges(&self) -> &MultiRangeVec<T> {
        &self.mr
    }

    /// 取得
    ///
    /// # Arguments
    ///
    /// * `point` - 点
    pub fn get(&self, point: T) -> Option<&U> {
        let index = self.mr.index_of(point);
        self.blocks.get(index)
    }
}

impl<T: Ord, U, const N: usize> From<MultiBlock<T, U, N>> for MultiBlockVec<T, U> {
    fn from(mb: MultiBlock<T, U, N>) -> Self {
        let mut blocks: Vec<U> = mb.blocks.into();
        blocks.push(mb.end);
        Self {
            mr: mb.mr.into(),
            blocks,
        }
    }
}
impl<T: Ord, U, const N: usize> TryFrom<MultiBlockVec<T, U>> for MultiBlock<T, U, N> {
    type Error = MultiRangeError;

    fn try_from(mut mb: MultiBlockVec<T, U>) -> Result<Self, Self::Error> {
        let end = mb.blocks.pop().unwrap();
        Ok(Self {
            mr: mb.mr.try_into()?,
            blocks: mb
                .blocks
                .try_into()
                .map_err(|_| MultiRangeError::InvalidLength)?,
            end,
        })
    }
}
