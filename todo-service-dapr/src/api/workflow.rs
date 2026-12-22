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

#[derive(Default, serde::Serialize, Clone)]
struct WorkflowReply {
    id: String,
    todo: Todo,
}

#[route(POST "/api/workflow")]
async fn workflow_schedule(cx: &Cx, Json(todo): Json<Todo>) -> Result<Json<WorkflowReply>> {
    match client(cx).schedule(&todo).await {
        Ok(instance_id) => Ok(Json(WorkflowReply {
            id: instance_id,
            todo,
        })),
        Err(err) => Err(topcoat::Error::from_anyhow(err)),
    }
}

mod instance_id {
    use topcoat::{
        Result,
        context::Cx,
        router::{content::Json, path_param, route},
    };

    use crate::client;

    path_param!(instance_id: String else bad_request);

    #[derive(Default, serde::Serialize, Clone)]
    struct WorkflowStatus {
        id: String,
        status: String,
    }

    #[route(GET "/api/workflow/{instance_id}")]
    pub(crate) async fn workflow_metadata(cx: &Cx) -> Result<Json<WorkflowStatus>> {
        let id = instance_id(cx)?.clone();

        match client(cx).metadata(&id).await {
            Ok(status) => Ok(Json(WorkflowStatus { id, status })),
            Err(err) => Err(topcoat::Error::from_anyhow(err)),
        }
    }

    #[derive(Default, serde::Serialize, serde::Deserialize, Clone)]
    struct WorkflowEvent {
        done: bool,
    }

    #[route(PUT "/api/workflow/{instance_id}")]
    pub(crate) async fn workflow_event(
        cx: &Cx,
        Json(event_payload): Json<WorkflowEvent>,
    ) -> Result<Json<WorkflowStatus>> {
        let id = instance_id(cx)?.clone();
        let payload = serde_json::to_string(&event_payload)?;

        if let anyhow::Result::Err(err) = client(cx).event(&id, &payload).await {
            return Err(topcoat::Error::from_anyhow(err));
        }

        match client(cx).metadata(&id).await {
            Ok(status) => Ok(Json(WorkflowStatus { id, status })),
            Err(err) => Err(topcoat::Error::from_anyhow(err)),
        }
    }

    #[route(PATCH "/api/workflow/{instance_id}")]
    pub(crate) async fn workflow_terminate(cx: &Cx) -> Result<()> {
        let id = instance_id(cx)?.clone();

        match client(cx).terminate(&id).await {
            Ok(ok) => Ok(ok),
            Err(err) => Err(topcoat::Error::from_anyhow(err)),
        }
    }

    #[route(DELETE "/api/workflow/{instance_id}")]
    pub(crate) async fn workflow_purge(cx: &Cx) -> Result<()> {
        let id = instance_id(cx)?.clone();

        match client(cx).purge(&id).await {
            Ok(ok) => Ok(ok),
            Err(err) => Err(topcoat::Error::from_anyhow(err)),
        }
    }
}
