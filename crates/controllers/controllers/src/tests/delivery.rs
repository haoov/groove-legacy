//! The delivery controller, one file per feature.

mod queue;

use crate::tests::fixture::{pooled_clone, until};
use crate::{Command as Cmd, delivery, dispatch};
