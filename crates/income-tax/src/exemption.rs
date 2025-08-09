//! 控除

use std::sync::LazyLock;

use shikiri::multi_block::MultiBlock;

use crate::income::Income;

pub(crate) static BASE_EXEMPTION: LazyLock<MultiBlock<Income, u64, 5>> = LazyLock::new(|| {
    shikiri::multi_block::MultiBlockVec::new(
        vec![
            (Income::new(1320000 - 1), 950000),
            (Income::new(3360000 - 1), 880000),
            (Income::new(4890000 - 1), 630000),
            (Income::new(6550000 - 1), 630000),
            (Income::new(23500000 - 1), 5800000),
        ],
        0,
    )
    .try_into()
    .unwrap()
});

pub(crate) static SALARY_EXEMPTION: u64 = 650000;

pub(crate) static SPECIAL_DEDUCTION_EXEMPTION: LazyLock<MultiBlock<Income, u64, 5>> =
    LazyLock::new(|| {
        shikiri::multi_block::MultiBlockVec::new(
            vec![
                (Income::new(580000 - 1), 0),
                (Income::new(850000 - 1), 630000),
                (Income::new(900000 - 1), 610000),
                (Income::new(950000 - 1), 510000),
                (Income::new(1000000 - 1), 410000),
                (Income::new(1050000 - 1), 310000),
                (Income::new(1100000 - 1), 210000),
                (Income::new(1150000 - 1), 110000),
                (Income::new(1200000 - 1), 60000),
                (Income::new(1230000 - 1), 30000),
            ],
            0,
        )
        .try_into()
        .unwrap()
    });

pub(crate) static DEDUCTION_EXEMPTION: u64 = 580000;
