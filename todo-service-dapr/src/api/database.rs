//!
//! @package Showcase-Workflow-Engines
//!
//! @file State API handlers
//! @copyright 2026-present Christoph Kappel <christoph@unexist.dev>
//! @version $Id$
//!
//! This program can be distributed under the terms of the GNU GPLv2.
//! See the file LICENSE for details.
//!

use topcoat::{
    Result,
    context::Cx,
    router::{content::Json, route},
};

use crate::{client, todo::Todo};

#[route(POST "/api/database")]
async fn persistent(cx: &Cx, Json(todo): Json<Todo>) -> Result<()> {
    match client(cx).persist(&todo).await {
        Ok(ok) => Ok(ok),
        Err(err) => Err(topcoat::Error::from_anyhow(err)),
    }
}

#[route(GET "/api/database")]
async fn hydrate(cx: &Cx) -> Result<Json<Todo>> {
    match client(cx).hydrate().await {
        Ok(ok) => Ok(Json(ok)),
        Err(err) => Err(topcoat::Error::from_anyhow(err)),
    }
}
