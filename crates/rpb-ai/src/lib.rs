use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AiError {
    #[error("AI features are disabled (AI Off Mode)")]
    Disabled,
    #[error("Explicit user consent is required before sending context to external AI")]
    ConsentRequired,
    #[error("Private Session context cannot be sent to external AI automatically")]
    PrivateSessionBlocked,
    #[error("No suitable model available for this task")]
    NoModelAvailable,
    #[error("Human approval required for high-risk agent action: {0}")]
    ApprovalRequired(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderLocality {
    Local,
    External,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelDescriptor {
    pub id: String,
    pub provider: String,
    pub locality: ProviderLocality,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiTaskPrivacy {
    Normal,
    Sensitive,
}

/// Privacy-first AI Model Router (`RB-03-010`, `RPB-DOC-08 §4.2`).
#[derive(Debug, Clone)]
pub struct ModelRouter {
    pub ai_enabled: bool,
    models: Vec<ModelDescriptor>,
}

impl Default for ModelRouter {
    fn default() -> Self {
        Self::new(true)
    }
}

impl ModelRouter {
    pub fn new(ai_enabled: bool) -> Self {
        Self {
            ai_enabled,
            models: Vec::new(),
        }
    }

    pub fn register_model(&mut self, model: ModelDescriptor) {
        self.models.retain(|m| m.id != model.id);
        self.models.push(model);
    }

    pub fn list_models(&self) -> &[ModelDescriptor] {
        &self.models
    }

    pub fn select_model(
        &self,
        privacy: AiTaskPrivacy,
        offline: bool,
    ) -> Result<&ModelDescriptor, AiError> {
        if !self.ai_enabled {
            return Err(AiError::Disabled);
        }
        if privacy == AiTaskPrivacy::Sensitive || offline {
            if let Some(local) = self
                .models
                .iter()
                .find(|m| m.locality == ProviderLocality::Local)
            {
                return Ok(local);
            }
            if offline {
                return Err(AiError::NoModelAvailable);
            }
        }
        self.models.first().ok_or(AiError::NoModelAvailable)
    }
}

/// Checks explicit consent before sharing browsing context with an AI model (`RPB-DOC-08 §5.2`).
pub fn check_context_consent(
    locality: ProviderLocality,
    is_private_session: bool,
    user_consented: bool,
) -> Result<(), AiError> {
    if locality == ProviderLocality::External {
        if is_private_session && !user_consented {
            return Err(AiError::PrivateSessionBlocked);
        }
        if !user_consented {
            return Err(AiError::ConsentRequired);
        }
    }
    Ok(())
}

/// AI Agent action risk categories (`RB-04-014`, `RPB-DOC-08 §7.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentAction {
    ReadDom,
    SummarizePage,
    SubmitForm,
    DeleteFile,
    UploadDocument,
    ChangeSecuritySettings,
    RunActiveScan,
}

impl AgentAction {
    pub fn requires_human_approval(self) -> bool {
        matches!(
            self,
            AgentAction::SubmitForm
                | AgentAction::DeleteFile
                | AgentAction::UploadDocument
                | AgentAction::ChangeSecuritySettings
                | AgentAction::RunActiveScan
        )
    }
}

/// Human Approval Gate for AI Agents (`RB-04-014`).
pub fn authorize_agent_action(action: AgentAction, human_approved: bool) -> Result<(), AiError> {
    if action.requires_human_approval() && !human_approved {
        return Err(AiError::ApprovalRequired(format!("{action:?}")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_router_prefers_local_for_sensitive_and_offline() {
        let mut router = ModelRouter::new(true);
        router.register_model(ModelDescriptor {
            id: "cloud-gpt".into(),
            provider: "external".into(),
            locality: ProviderLocality::External,
        });
        router.register_model(ModelDescriptor {
            id: "ollama-llama".into(),
            provider: "ollama".into(),
            locality: ProviderLocality::Local,
        });

        let sensitive = router.select_model(AiTaskPrivacy::Sensitive, false).unwrap();
        assert_eq!(sensitive.id, "ollama-llama");

        let offline = router.select_model(AiTaskPrivacy::Normal, true).unwrap();
        assert_eq!(offline.id, "ollama-llama");

        router.ai_enabled = false;
        assert!(matches!(
            router.select_model(AiTaskPrivacy::Normal, false),
            Err(AiError::Disabled)
        ));
    }

    #[test]
    fn context_consent_blocks_external_without_approval() {
        assert!(check_context_consent(ProviderLocality::Local, false, false).is_ok());
        assert!(matches!(
            check_context_consent(ProviderLocality::External, false, false),
            Err(AiError::ConsentRequired)
        ));
        assert!(matches!(
            check_context_consent(ProviderLocality::External, true, false),
            Err(AiError::PrivateSessionBlocked)
        ));
        assert!(check_context_consent(ProviderLocality::External, true, true).is_ok());
    }

    #[test]
    fn human_approval_gate_blocks_high_risk_agent_actions() {
        assert!(authorize_agent_action(AgentAction::ReadDom, false).is_ok());
        assert!(authorize_agent_action(AgentAction::SummarizePage, false).is_ok());
        assert!(matches!(
            authorize_agent_action(AgentAction::SubmitForm, false),
            Err(AiError::ApprovalRequired(_))
        ));
        assert!(authorize_agent_action(AgentAction::SubmitForm, true).is_ok());
        assert!(matches!(
            authorize_agent_action(AgentAction::DeleteFile, false),
            Err(AiError::ApprovalRequired(_))
        ));
    }
}

