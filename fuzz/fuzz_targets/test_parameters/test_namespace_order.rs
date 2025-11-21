#![no_main]

use libfuzzer_sys::fuzz_target;
use order_theory::property_checks::{
    assert_predecessor_except_for_least, assert_successor_except_for_greatest,
};
use willow_data_model::test_parameters::TestNamespace;

fuzz_target!(|data: (TestNamespace, TestNamespace, TestNamespace,)| {
    let (t1, t2, t3) = data;

    assert_predecessor_except_for_least(&t1, &t2, &t3);
    assert_successor_except_for_greatest(&t1, &t2, &t3);
});
