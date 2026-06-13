#![allow(dead_code)]

#[derive(Debug, Default)]
pub struct AppState {
    pub style_decision: StyleDecision,
    pub evolution_history: EvolutionHistory,
}

#[derive(Debug, Default)]
pub struct StyleDecision {
    pub observation_bucket: ObservationBucket,
    pub inferred_decision: InferredDecision,
}

#[derive(Debug, Default)]
pub struct ObservationBucket;

#[derive(Debug, Default)]
pub struct InferredDecision;

#[derive(Debug, Default)]
pub struct EvolutionHistory;
