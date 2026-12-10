//! The view of a blank value: it draws nothing, and screen readers hear the locale's "no value".

use nsh_core::AccessibilityValue;
use nsh_core::prelude::*;

/// The test id of every blank value's view, which gen-ui's missing-value check selects.
pub const MISSING_VALUE_TEST_ID: &str = "fin-ui-missing-value";

/// Marks `element`, which draws a blank value, so that screen readers hear `no_value` as its value and UI tests
/// find it by [`MISSING_VALUE_TEST_ID`]. Its label and look stay as they are.
pub fn missing_value<E: Accessible + Interactive>(element: E, no_value: &str) -> E {
    element
        .accessibility_value(Some(AccessibilityValue {
            text: Some(no_value.into()),
            ..AccessibilityValue::default()
        }))
        .test_id(MISSING_VALUE_TEST_ID)
}
