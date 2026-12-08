//!
//! @package Showcase-Workflow-Engines
//!
//! @file Todo database entry
//! @copyright 2026-present Christoph Kappel <christoph@unexist.dev>
//! @version $Id$
//!
//! This program can be distributed under the terms of the GNU GPLv2.
//! See the file LICENSE for details.
//!
use std::sync::Arc;

use tokio::sync::Mutex;

use crate::todo::Todo;

use topcoat::Result;

#[derive(Default)]
pub(crate) struct TodoDatabase {
    list: Arc<Mutex<Vec<Todo>>>,
}

impl TodoDatabase {
    pub(crate) fn push(&self, todo: &Todo) {
        if let Ok(mut list) = self.list.try_lock() {
            list.push(todo.clone());
        }
    }

    pub(crate) async fn get_all(&self) -> Result<Vec<Todo>> {
        Ok(self.list.lock().await.clone())
    }
}
