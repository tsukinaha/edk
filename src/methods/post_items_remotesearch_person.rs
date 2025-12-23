use super::*;
use crate::Request;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[doc = "Requires authentication as administrator"]
#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct PostItemsRemotesearchPerson {
    pub body: ProvidersRemoteSearchQueryProvidersPersonLookupInfo,
}

impl Request for PostItemsRemotesearchPerson {
    type Response = Vec<RemoteSearchResult>;

    type Body = ProvidersRemoteSearchQueryProvidersPersonLookupInfo;

    type Params = ();

    const METHOD: Method = Method::POST;

    const PATH: &'static str = "/Items/RemoteSearch/Person";

    fn body(&self) -> Option<&Self::Body> {

        Some(&self.body)
    }
}
