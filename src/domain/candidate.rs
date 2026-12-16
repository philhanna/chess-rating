//! A search result awaiting the user's choice.

/// One of several members matching a name search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The provider's member ID, which can be passed back to fetch ratings.
    pub id: String,

    /// First and last name, as recorded by the provider.
    pub name: String,

    /// The member's state, if recorded; helps tell namesakes apart.
    pub state: Option<String>,
}
