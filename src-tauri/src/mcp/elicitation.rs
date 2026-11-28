//! Ask the human behind an MCP client for decisions agents would otherwise answer (SEP-2322).
//!
//! Domain code reports a missing decision as [`Error::DecisionRequired`]. Clients that negotiated
//! protocol `2026-07-28` and advertise form elicitation receive an `InputRequiredResult`, show the
//! question to their user and retry the call with the answer. Older clients keep the documented
//! argument contract, so agents still pass `confirm`, `overwrite` or `cpu_iteration_decision`.
use crate::error::Error;
use rmcp::{
    model::{
        ElicitRequest, ElicitRequestParams, ElicitationAction, InputRequest, InputRequests,
        InputRequiredResult, InputResponses, ProtocolVersion,
    },
    service::RequestContext,
    RoleServer,
};
use serde_json::{json, Value};

/// The per-request ability to ask a person, plus answers returned by a retried request.
pub(super) struct Interaction {
    enabled: bool,
    responses: InputResponses,
}

/// The user declined a decision, so the server must not proceed.
#[derive(Debug, PartialEq)]
pub(super) struct Declined(pub &'static str);

impl Interaction {
    /// Allow questions only for clients that can receive MRTR form elicitation.
    pub fn new(context: &RequestContext<RoleServer>, responses: Option<InputResponses>) -> Self {
        let modern = context
            .protocol_version()
            .is_some_and(|version| version >= ProtocolVersion::V_2026_07_28);
        let form = context
            .client_capabilities()
            .and_then(|capabilities| capabilities.elicitation)
            // An empty elicitation capability means form mode for backwards compatibility.
            .is_some_and(|elicitation| elicitation.form.is_some() || elicitation.url.is_none());
        Self {
            enabled: modern && form,
            responses: responses.unwrap_or_default(),
        }
    }

    /// Run without a person in the loop, as legacy clients do.
    #[cfg(test)]
    pub fn unattended() -> Self {
        Self {
            enabled: false,
            responses: InputResponses::new(),
        }
    }

    /// Merge accepted answers into the tool arguments; any refusal stops the call.
    pub fn apply(&self, args: &mut Value) -> Result<(), Declined> {
        for question in QUESTIONS {
            let Some(response) = self.responses.get(question.argument) else {
                continue;
            };
            let answer = &response["content"][question.argument];
            let accepted = response["action"] == json!(ElicitationAction::Accept)
                && !answer.is_null()
                && *answer != json!(false);
            if !accepted {
                return Err(Declined(question.argument));
            }
            args[question.argument] = answer.clone();
        }
        Ok(())
    }

    /// Convert a missing decision into a question when this client can ask its user.
    pub fn ask(&self, error: &Error) -> Option<InputRequiredResult> {
        let Error::DecisionRequired { argument, message } = error else {
            return None;
        };
        if !self.enabled || self.responses.contains_key(*argument) {
            return None;
        }
        let question = QUESTIONS.iter().find(|q| q.argument == *argument)?;
        let request = ElicitRequest::new(ElicitRequestParams::FormElicitationParams {
            meta: None,
            message: message.clone(),
            requested_schema: serde_json::from_value(question.schema())
                .expect("elicitation schemas are valid"),
        });
        let mut requests = InputRequests::new();
        requests.insert(argument.to_string(), InputRequest::Elicitation(request));
        Some(InputRequiredResult::new(Some(requests), None))
    }
}

/// One decision a person can make on behalf of the agent.
struct Question {
    argument: &'static str,
    title: &'static str,
    choices: &'static [(&'static str, &'static str)],
}

const QUESTIONS: &[Question] = &[
    Question {
        argument: "confirm",
        title: "Confirm permanently",
        choices: &[],
    },
    Question {
        argument: "overwrite",
        title: "Replace the existing file",
        choices: &[],
    },
    Question {
        argument: "cpu_iteration_decision",
        title: "CPU iterations",
        choices: &[
            ("limit_30", "Limit to 30 iterations (faster)"),
            ("continue", "Keep all iterations (slower)"),
        ],
    },
];

impl Question {
    /// A single-field form: a yes/no switch, or a titled single choice.
    fn schema(&self) -> Value {
        let field = if self.choices.is_empty() {
            json!({"type":"boolean","title":self.title,"default":false})
        } else {
            let options: Vec<_> = self
                .choices
                .iter()
                .map(|(value, title)| json!({"const":value,"title":title}))
                .collect();
            json!({"type":"string","title":self.title,"oneOf":options})
        };
        json!({"type":"object","properties":{self.argument:field},"required":[self.argument]})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::decision_required;

    fn asking() -> Interaction {
        Interaction {
            enabled: true,
            responses: InputResponses::new(),
        }
    }

    fn answered(argument: &str, action: &str, value: Value) -> Interaction {
        Interaction {
            enabled: true,
            responses: [(
                argument.to_string(),
                json!({"action":action,"content":{argument:value}}),
            )]
            .into(),
        }
    }

    #[test]
    fn every_question_has_a_valid_form_schema() {
        for question in QUESTIONS {
            let error = decision_required(question.argument, "Decide");
            let request = serde_json::to_value(asking().ask(&error).unwrap()).unwrap();
            let form = &request["inputRequests"][question.argument]["params"];
            assert_eq!(form["message"], "Decide");
            assert_eq!(form["requestedSchema"]["required"][0], question.argument);
        }
    }

    #[test]
    fn unattended_or_already_answered_calls_keep_the_argument_error() {
        let error = decision_required("confirm", "Delete?");
        assert!(Interaction::unattended().ask(&error).is_none());
        assert!(answered("confirm", "accept", json!(true))
            .ask(&error)
            .is_none());
        assert!(asking()
            .ask(&crate::error::message("plain failure"))
            .is_none());
    }

    #[test]
    fn accepted_answers_become_arguments() {
        let mut args = json!({"id":"song"});
        answered("cpu_iteration_decision", "accept", json!("limit_30"))
            .apply(&mut args)
            .unwrap();
        assert_eq!(args["cpu_iteration_decision"], "limit_30");
        answered("confirm", "accept", json!(true))
            .apply(&mut args)
            .unwrap();
        assert_eq!(args["confirm"], true);
    }

    #[test]
    fn declined_cancelled_or_negative_answers_stop_the_call() {
        for interaction in [
            answered("confirm", "decline", Value::Null),
            answered("confirm", "cancel", Value::Null),
            answered("overwrite", "accept", json!(false)),
        ] {
            let mut args = json!({});
            assert!(interaction.apply(&mut args).is_err());
            assert_eq!(args, json!({}));
        }
    }
}
