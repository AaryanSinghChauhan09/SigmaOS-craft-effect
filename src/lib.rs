#![forbid(unsafe_code)]
//! Craft visual effects (VFX) compositor filter graph for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EffectError {
    #[error("effect intensity out of 0.0..=1.0 range")]
    InvalidIntensity,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EffectKind {
    Blur { radius: f32 },
    Vignette { intensity: f32 },
    Sharpen { amount: f32 },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EffectChain {
    pub effects: Vec<EffectKind>,
}

impl EffectChain {
    pub fn add_vignette(&mut self, intensity: f32) -> Result<(), EffectError> {
        if !(0.0..=1.0).contains(&intensity) {
            return Err(EffectError::InvalidIntensity);
        }
        self.effects.push(EffectKind::Vignette { intensity });
        Ok(())
    }

    pub fn add_blur(&mut self, radius: f32) {
        self.effects.push(EffectKind::Blur {
            radius: radius.max(0.0),
        });
    }

    pub fn to_filter_css(&self) -> String {
        let mut parts = Vec::new();
        for e in &self.effects {
            if let EffectKind::Blur { radius } = e {
                parts.push(format!("blur({radius}px)"));
            }
        }
        if parts.is_empty() {
            "none".to_string()
        } else {
            parts.join(" ")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_effect_chain_css_filter_aaa() {
        // Arrange
        let mut chain = EffectChain::default();
        chain.add_blur(4.0);
        chain.add_vignette(0.5).unwrap();

        // Act
        let css = chain.to_filter_css();

        // Assert
        assert_eq!(css, "blur(4px)");
        assert_eq!(chain.effects.len(), 2);
    }

    #[test]
    fn test_invalid_vignette_intensity_fails_fast_aaa() {
        // Arrange
        let mut chain = EffectChain::default();

        // Act
        let res = chain.add_vignette(1.5);

        // Assert
        assert_eq!(res, Err(EffectError::InvalidIntensity));
    }
}
