//! Feasibility spike for prototype C (LP-52): a small language model as the predictor of the
//! text strings of agent logs, run on the CPU with integer arithmetic only, so that packing and
//! unpacking on different CPUs see the same probabilities. Not part of `bench`; see ADR 0034.

pub mod cli;
pub mod fixed;
pub mod measure;
pub mod model;
pub mod safetensors;
pub mod strings;
pub mod tokenizer;
