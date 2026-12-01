//!
//! @package Showcase-Workflow-Engines
//!
//! @file Todo client entry
//! @copyright 2026-present Christoph Kappel <christoph@unexist.dev>
//! @version $Id$
//!
//! This program can be distributed under the terms of the GNU GPLv2.
//! See the file LICENSE for details.
//!

use std::fmt;

#[derive(Default, serde::Deserialize, serde::Serialize, Clone)]
pub(crate) struct Todo {
    pub(crate) title: String,
    pub(crate) description: String,
    pub(crate) done: bool,
}

impl fmt::Display for Todo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "(title={}, descr={}, done={})",
            self.title, self.description, self.done
        )
    }
}
