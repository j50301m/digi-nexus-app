pub mod card_localizations;
pub mod cards;
pub mod decks;
pub mod replays;
pub mod users;

pub mod prelude {
    pub use super::card_localizations::Entity as CardLocalizations;
    pub use super::cards::Entity as Cards;
    pub use super::decks::Entity as Decks;
    pub use super::replays::Entity as Replays;
    pub use super::users::Entity as Users;
}
