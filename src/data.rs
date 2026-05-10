use chrono::NaiveDate;
use url::Url;

use serde::Serializer;

use serde::Serialize;

use serde::Deserializer;

use serde::Deserialize;

#[derive(Debug, Clone)]
pub(crate) enum ResumeDate {
    Date(NaiveDate),
    Present,
}

impl<'de> Deserialize<'de> for ResumeDate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        if s.eq_ignore_ascii_case("present") {
            Ok(ResumeDate::Present)
        } else {
            NaiveDate::parse_from_str(&s, "%Y-%m-%d")
                .or_else(|_| NaiveDate::parse_from_str(&s, "%m-%d-%Y"))
                .or_else(|_| NaiveDate::parse_from_str(&s, "%d-%m-%Y"))
                .map(ResumeDate::Date)
                .map_err(serde::de::Error::custom)
        }
    }
}

impl Serialize for ResumeDate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            ResumeDate::Present => serializer.serialize_str("present"),
            ResumeDate::Date(date) => date.serialize(serializer),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Affiliations {
    pub(crate) endDate: Option<ResumeDate>,
    pub(crate) highlights: Vec<String>,
    pub(crate) location: String,
    pub(crate) name: String,
    pub(crate) position: String,
    pub(crate) startDate: Option<ResumeDate>,
    pub(crate) url: Option<Url>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Awards {
    pub(crate) date: Option<ResumeDate>,
    pub(crate) highlights: Option<Vec<String>>,
    pub(crate) issuer: String,
    pub(crate) location: String,
    pub(crate) title: String,
    pub(crate) url: Option<Url>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Certificates {
    pub(crate) date: Option<ResumeDate>,
    pub(crate) issuer: String,
    pub(crate) name: String,
    pub(crate) url: Option<Url>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Education {
    pub(crate) degree: String,
    pub(crate) endDate: Option<ResumeDate>,
    pub(crate) highlights: Option<Vec<String>>,
    pub(crate) honors: Option<Vec<String>>,
    pub(crate) location: String,
    pub(crate) major: String,
    pub(crate) name: String,
    pub(crate) url: Option<Url>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Experience {
    pub(crate) endDate: Option<ResumeDate>,
    pub(crate) highlights: Vec<String>,
    pub(crate) location: String,
    pub(crate) name: String,
    pub(crate) position: String,
    pub(crate) startDate: Option<ResumeDate>,
    pub(crate) url: Option<Url>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Languages {
    pub(crate) fluency: String,
    pub(crate) language: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Location {
    pub(crate) city: String,
    pub(crate) country: Option<String>,
    pub(crate) postalCode: Option<String>,
    pub(crate) region: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Profiles {
    pub(crate) network: String,
    pub(crate) url: Option<Url>,
    pub(crate) username: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Personal {
    pub(crate) email: String,
    pub(crate) github: String,
    pub(crate) linkedin: String,
    pub(crate) location: Location,
    pub(crate) name: String,
    pub(crate) phone: Option<String>,
    pub(crate) profiles: Vec<Profiles>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Projects {
    pub(crate) endDate: Option<ResumeDate>,
    pub(crate) highlights: Vec<String>,
    pub(crate) name: String,
    pub(crate) skills: Vec<String>,
    pub(crate) startDate: Option<ResumeDate>,
    pub(crate) url: Option<Url>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Publications {
    pub(crate) name: String,
    pub(crate) publisher: String,
    pub(crate) releaseDate: Option<ResumeDate>,
    pub(crate) url: Option<Url>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct References {
    pub(crate) name: String,
    pub(crate) reference: String,
    pub(crate) url: Option<Url>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Skills {
    pub(crate) category: String,
    pub(crate) skills: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Resume {
    #[serde(default)]
    pub(crate) affiliation: Option<String>,
    #[serde(default)]
    pub(crate) affiliations: Option<Vec<Affiliations>>,
    #[serde(default)]
    pub(crate) awards: Option<Vec<Awards>>,
    #[serde(default)]
    pub(crate) certificates: Option<Vec<Certificates>>,
    #[serde(default)]
    pub(crate) education: Option<Vec<Education>>,
    #[serde(default)]
    pub(crate) experience: Option<Vec<Experience>>,
    #[serde(default)]
    pub(crate) interests: Option<Vec<String>>,
    #[serde(default)]
    pub(crate) languages: Option<Vec<Languages>>,
    pub(crate) personal: Personal,
    #[serde(default)]
    pub(crate) projects: Option<Vec<Projects>>,
    #[serde(default)]
    pub(crate) publications: Option<Vec<Publications>>,
    #[serde(default)]
    pub(crate) references: Option<Vec<References>>,
    #[serde(default)]
    pub(crate) skills: Option<Vec<Skills>>,
}
