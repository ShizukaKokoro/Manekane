//! 所得税の税率

use std::sync::LazyLock;

use shikiri::multi_block::MultiBlock;

use crate::income::Income;

static TAX_RATE: LazyLock<MultiBlock<Income, u8, 6>> = LazyLock::new(|| {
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
static TAX_EXEMPTION: LazyLock<MultiBlock<Income, u64, 6>> = LazyLock::new(|| {
    let exemption = [0, 97500, 427500, 636000, 1536000, 2796000];
    let ranges = TAX_RATE
        .iter()
        .map(|(income, _)| *income)
        .zip(exemption)
        .collect::<Vec<_>>();
    shikiri::multi_block::MultiBlockVec::new(ranges, 4796000)
        .try_into()
        .unwrap()
});

/// 所得税
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IncomeTax(u64);

/// 所得税の区間ごとの計算
///
/// 所得税法第89条
pub fn income_tax_block(income: &Income) -> [IncomeTax; 7] {
    let mut income_tax = [IncomeTax(0); 7];
    // 国税通則法第118条
    let income = Income::new(income.value() - income.value() % 1000);

    // 累進課税
    let mut prev_limit = 0;
    for (index, (limit, rate)) in TAX_RATE.iter().enumerate() {
        if income > *limit {
            let limit = limit.value() + 1;
            income_tax[index] = IncomeTax((limit - prev_limit) / 100 * *rate as u64);
            prev_limit = limit;
        } else {
            income_tax[index] = IncomeTax((income.value() - prev_limit) / 100 * *rate as u64);
            break;
        }
    }

    income_tax
}

/// 所得税の計算
///
/// 所得税法第89条
pub fn income_tax(income: &Income) -> IncomeTax {
    // 国税通則法第118条
    let income = Income::new(income.value() - income.value() % 1000);

    let rate = *TAX_RATE.get(&income);
    let exemption = *TAX_EXEMPTION.get(&income);

    IncomeTax(income.value() / 100 * rate as u64 - exemption)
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
        let result = income_tax_block(&income)
            .iter()
            .fold(IncomeTax(0), |acc, &x| IncomeTax(acc.0 + x.0));
        assert_eq!(result, expected);

        let result_fast = income_tax(&income);
        assert_eq!(result_fast, expected);
    }
}
