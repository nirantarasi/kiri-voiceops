//! Rune Core State Machine for Kai Desktop.
//!
//! Models asynchronous and destructive action lifecycles using `rune_core::machine`
//! fencing tokens (`Attempt`, `Seq`) to prevent race conditions and out-of-order execution.

use kai_domain::{ContainerAction, ContainerId};
use rune_core::machine::{Attempt, Effects, Seq};

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum ActionState {
    #[default]
    Idle,
    Confirming {
        id: ContainerId,
        action: ContainerAction,
        attempt: Attempt,
    },
    Executing {
        id: ContainerId,
        action: ContainerAction,
        attempt: Attempt,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionEvent {
    Request(ContainerId, ContainerAction),
    Confirm(Attempt),
    Cancel,
    Finished(Attempt),
    Failed(Attempt, String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionEffect {
    PromptConfirmation(ContainerId, ContainerAction),
    Execute(ContainerId, ContainerAction, Attempt),
    NotifyDone(String),
    NotifyFailed(String),
}

pub fn step_action(
    seq: &mut Seq,
    state: &mut ActionState,
    event: ActionEvent,
) -> Effects<ActionEffect> {
    match (&*state, event) {
        (ActionState::Idle, ActionEvent::Request(id, action)) => {
            if action.is_destructive() {
                let attempt = seq.next();
                *state = ActionState::Confirming {
                    id: id.clone(),
                    action,
                    attempt,
                };
                Effects::one(ActionEffect::PromptConfirmation(id, action))
            } else {
                let attempt = seq.next();
                *state = ActionState::Executing {
                    id: id.clone(),
                    action,
                    attempt,
                };
                Effects::one(ActionEffect::Execute(id, action, attempt))
            }
        }
        (ActionState::Confirming { id, action, attempt }, ActionEvent::Confirm(a))
            if *attempt == a =>
        {
            let next_attempt = seq.next();
            let id = id.clone();
            let action = *action;
            *state = ActionState::Executing {
                id: id.clone(),
                action,
                attempt: next_attempt,
            };
            Effects::one(ActionEffect::Execute(id, action, next_attempt))
        }
        (ActionState::Confirming { .. }, ActionEvent::Cancel) => {
            *state = ActionState::Idle;
            Effects::none()
        }
        (ActionState::Executing { attempt, .. }, ActionEvent::Finished(a)) if *attempt == a => {
            *state = ActionState::Idle;
            Effects::none()
        }
        (ActionState::Executing { attempt, .. }, ActionEvent::Failed(a, err)) if *attempt == a => {
            *state = ActionState::Idle;
            Effects::one(ActionEffect::NotifyFailed(err))
        }
        _ => Effects::none(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(s: &str) -> ContainerId {
        ContainerId::new(s).unwrap()
    }

    #[test]
    fn non_destructive_action_executes_immediately_with_attempt() {
        let mut seq = Seq::default();
        let mut state = ActionState::Idle;
        let cid = id("web");

        let effects = step_action(
            &mut seq,
            &mut state,
            ActionEvent::Request(cid.clone(), ContainerAction::Stop),
        );

        assert_eq!(
            effects,
            Effects::one(ActionEffect::Execute(
                cid.clone(),
                ContainerAction::Stop,
                Attempt(1)
            ))
        );
        assert_eq!(
            state,
            ActionState::Executing {
                id: cid,
                action: ContainerAction::Stop,
                attempt: Attempt(1),
            }
        );
    }

    #[test]
    fn destructive_action_prompts_confirmation_and_fences_with_attempt() {
        let mut seq = Seq::default();
        let mut state = ActionState::Idle;
        let cid = id("old");

        // 1. Request remove
        let effects = step_action(
            &mut seq,
            &mut state,
            ActionEvent::Request(cid.clone(), ContainerAction::Remove),
        );
        assert_eq!(
            effects,
            Effects::one(ActionEffect::PromptConfirmation(
                cid.clone(),
                ContainerAction::Remove
            ))
        );
        assert_eq!(
            state,
            ActionState::Confirming {
                id: cid.clone(),
                action: ContainerAction::Remove,
                attempt: Attempt(1),
            }
        );

        // 2. Outdated confirm attempt is rejected
        let stale_effects = step_action(&mut seq, &mut state, ActionEvent::Confirm(Attempt(999)));
        assert_eq!(stale_effects, Effects::none());
        assert!(matches!(state, ActionState::Confirming { .. }));

        // 3. Valid confirm triggers execution with next fenced attempt
        let confirm_effects = step_action(&mut seq, &mut state, ActionEvent::Confirm(Attempt(1)));
        assert_eq!(
            confirm_effects,
            Effects::one(ActionEffect::Execute(
                cid.clone(),
                ContainerAction::Remove,
                Attempt(2)
            ))
        );
        assert_eq!(
            state,
            ActionState::Executing {
                id: cid,
                action: ContainerAction::Remove,
                attempt: Attempt(2),
            }
        );
    }

    #[test]
    fn cancel_confirmation_resets_to_idle() {
        let mut seq = Seq::default();
        let mut state = ActionState::Idle;
        let cid = id("db");

        step_action(
            &mut seq,
            &mut state,
            ActionEvent::Request(cid, ContainerAction::Kill),
        );
        assert!(matches!(state, ActionState::Confirming { .. }));

        let effects = step_action(&mut seq, &mut state, ActionEvent::Cancel);
        assert_eq!(effects, Effects::none());
        assert_eq!(state, ActionState::Idle);
    }
}
