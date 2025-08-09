//! 所得

/// 所得
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Income(u64);
impl Income {
    /// 生成
    pub(crate) const fn new(income: u64) -> Self {
        Self(income)
    }

    /// 取得
    pub(crate) fn value(&self) -> u64 {
        self.0
    }
}
