//!
//! @package Showcase-Workflow-Engines
//!
//! @file Workflow handlers
//! @copyright 2026-present Christoph Kappel <christoph@unexist.dev>
//! @version $Id$
//!
//! This program can be distributed under the terms of the GNU GPLv2.
//! See the file LICENSE for details.
//!
use std::time::Duration;

use dapr::workflow::{
    ActivityContext, ActivityContextExt, ActivityOptions, RegistryExt, RetryPolicy, WorkflowClient,
    WorkflowContext, WorkflowContextExt,
};
use log::info;
use stdext::function_name;

use crate::todo::Todo;

pub const TODO_WORKFLOW: &str = "TodoWorkflow";
pub const TODO_EVENT: &str = "TodoEvent";
const SUCCESS_ACTIVITY: &str = "SuccessActivity";

async fn test_workflow(ctx: WorkflowContext) -> dapr::workflow::Result<Option<String>> {
    let input: String = ctx.get_input_typed()?;

    info!("Workflow {}: Input received {}", ctx.instance_id(), input);
    info!("Workflow {}: Waiting for event", ctx.instance_id());

    let payload: String = ctx
        .wait_for_external_event_typed(TODO_EVENT, Some(Duration::from_secs(60)))
        .await?;

    info!(
        "Workflow {}: Event received with payload={}",
        ctx.instance_id(),
        payload
    );

    let retry_policy = RetryPolicy::new(3, Duration::from_millis(100))
        .with_backoff_coefficient(2.0)
        .with_max_retry_interval(Duration::from_secs(1));

    let result: String = ctx
        .call_activity_with_options_typed(
            SUCCESS_ACTIVITY,
            ActivityOptions::new()
                .try_with_input(input)?
                .with_retry_policy(retry_policy),
        )
        .await?;

    info!("Workflow {}: Result received {}", ctx.instance_id(), result);

    Ok(Some(result))
}

async fn todo_activity(
    ctx: ActivityContext,
    input: Option<String>,
) -> dapr::workflow::Result<Option<String>> {
    let input: String = ctx.get_input(input.as_deref())?;
    let mut todo: Todo = serde_json::from_str(&input)?;

    todo.done = !todo.done;

    info!("{}: input: {}", function_name!(), todo);

    Ok(Some(serde_json::to_string(&todo)?))
}

pub fn create_client() -> impl Future<Output = anyhow::Result<WorkflowClient>> {
    async {
        let mut workflow_client = WorkflowClient::new().await?;

        /* Register workflow and activities */
        workflow_client
            .registry_mut()
            .add_workflow(TODO_WORKFLOW, test_workflow);

        workflow_client
            .registry_mut()
            .add_activity(SUCCESS_ACTIVITY, todo_activity);

        Ok(workflow_client)
    }
}
