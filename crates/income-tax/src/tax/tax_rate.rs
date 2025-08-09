//! 所得税の税率

use std::sync::LazyLock;

use shikiri::multi_block::MultiBlock;

use crate::income::Income;

static TAX_RATE: LazyLock<MultiBlock<Income, u128, 6>> = LazyLock::new(|| {
    shikiri::multi_block::MultiBlockVec::new(
        vec![
            (Income::new(1950000 - 1), 5),
            (Income::new(3300000 - 1), 10),
            (Income::new(6950000 - 1), 20),
            (Income::new(9000000 - 1), 23),
            (Income::new(18000000 - 1), 33),
            (Income::new(40000000 - 1), 40),
        ],
        45,
    )
    .try_into()
    .unwrap()
});

/// 所得税
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IncomeTax(u64);

/// 所得税の計算
///
/// 所得税法第89条
pub fn income_tax(income: &Income) -> IncomeTax {
    let mut tax = 0;
    // 国税通則法第118条
    let income = Income::new(income.value() - income.value() % 1000);

    // 累進課税
    let mut prev_limit = 0;
    for (limit, rate) in TAX_RATE.iter() {
        if income > *limit {
            let limit = limit.value() + 1;
            tax += (limit - prev_limit) / 100 * *rate as u64;
            prev_limit = limit;
        } else {
            tax += (income.value() - prev_limit) / 100 * *rate as u64;
            break;
        }
    }

    IncomeTax(tax)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(Income::new(3000000), IncomeTax(202500))]
    #[case(Income::new(6500000), IncomeTax(872500))]
    #[case(Income::new(7000000), IncomeTax(974000))]
    fn test_income_tax(#[case] income: Income, #[case] expected: IncomeTax) {
        let result = income_tax(&income);
        assert_eq!(result, expected);
    }
}
