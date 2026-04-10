//! Execution Plan — what the OS actually does to fulfill an intent

use crate::SurfaceAction;

/// A fully resolved execution plan for an intent
#[derive(Debug, Clone)]
pub struct ExecutionPlan {
    /// Human-readable description of what will happen
    pub description: String,
    /// Ordered steps to execute
    pub steps: Vec<ExecutionStep>,
    /// Whether this plan requires user confirmation before executing
    pub requires_confirmation: bool,
    /// Whether to show UI to user (false = fully background)
    pub show_ui: bool,
}

impl ExecutionPlan {
    pub fn new(description: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            steps: Vec::new(),
            requires_confirmation: false,
            show_ui: false,
        }
    }

    pub fn add_step(mut self, step: ExecutionStep) -> Self {
        self.steps.push(step);
        self
    }

    pub fn requiring_confirmation(mut self) -> Self {
        self.requires_confirmation = true;
        self
    }

    pub fn showing_ui(mut self) -> Self {
        self.show_ui = true;
        self
    }
}

/// A single step in an execution plan
#[derive(Debug, Clone)]
pub struct ExecutionStep {
    pub description: String,
    pub action: SurfaceAction,
    /// Whether this step's output feeds into the next step
    pub pipes_to_next: bool,
}

impl ExecutionStep {
    pub fn new(description: impl Into<String>, action: SurfaceAction) -> Self {
        Self {
            description: description.into(),
            action,
            pipes_to_next: false,
        }
    }
}
