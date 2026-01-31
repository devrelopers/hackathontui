use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum SponsorTier {
    Platinum,
    Gold,
    Silver,
    Bronze,
}

impl std::fmt::Display for SponsorTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SponsorTier::Platinum => write!(f, "Platinum"),
            SponsorTier::Gold => write!(f, "Gold"),
            SponsorTier::Silver => write!(f, "Silver"),
            SponsorTier::Bronze => write!(f, "Bronze"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sponsor {
    pub id: Uuid,
    pub company_name: String,
    pub contact_name: String,
    pub contact_email: String,
    pub tier: SponsorTier,
    pub contribution_amount: f64,
    pub perks: Vec<String>,
}

impl Sponsor {
    pub fn new(company_name: String, contact_name: String, contact_email: String, tier: SponsorTier) -> Self {
        Self {
            id: Uuid::new_v4(),
            company_name,
            contact_name,
            contact_email,
            tier,
            contribution_amount: 0.0,
            perks: Vec::new(),
        }
    }
}
