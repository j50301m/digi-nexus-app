//! EX2-047 ADR-03 Pendulum Feet（ADR-03=ペンデュラムフィート） — Digimon / White / Level none / DP 3000 / play 3.
//! Traits: [D-Reaper] / [AA Defense Agent].
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with [D-Reaper] in its traits and 1
//!     [ADR-02 Searcher] among them to your hand. Place the remaining cards at the bottom of your
//!     deck in any order.
//! [Inherited] (none) · [Security] (none)
//! Q&A:
//!   Q3343 — you must add as MANY of the qualifying cards as possible (each add is mandatory when a
//!           candidate exists).
//!
//! - `[On Play]` reveal-add (EX2-008 two-group idiom). The two adds overlap ([ADR-02 Searcher] also
//!   has the [D-Reaper] trait), so to maximise the count (Q3343) the MORE RESTRICTIVE criterion goes
//!   FIRST: pick the [ADR-02 Searcher] (by name), then a [D-Reaper]-trait card over the REMAINING
//!   offsets. Since ADR-02 ⊂ D-Reaper, adding it first never blocks the second add from finding
//!   another qualifying card. Both are forced (`min == max == 1`) when a candidate exists; a criterion
//!   with no candidate is simply skipped. Both chosen offsets go to hand; the rest to the deck bottom.

use crate::card_query::catalog::ex2_047 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex2_047::GROUP_ADR02_SEARCHER;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex2_047::GROUP_D_REAPER_TRAIT;

use crate::decision::prompt::catalog::ex2_047::ADD_DREAPER_PROMPT;
use crate::decision::prompt::catalog::ex2_047::ADD_SEARCHER_PROMPT;

fn is_dreaper_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex2_047::TRAIT_EXACT_1.matches(&d)
}
fn is_searcher(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last Vec element; o < look <= len so the index is safe.
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let offsets_where = |pred: fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the [ADR-02 Searcher] add (the restrictive criterion, role 0 — Q3343
            // maximisation) and the [D-Reaper]-trait add are roles over the same reveal — "a distinct
            // second card" is the window's unconditional cross-role exclusion.
            let searcher_offsets = offsets_where(is_searcher);
            let dreaper_offsets = offsets_where(is_dreaper_trait);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_SEARCHER_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ADR02_SEARCHER.clone()),
                            eligible: searcher_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_DREAPER_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_D_REAPER_TRAIT.clone()),
                            eligible: dreaper_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-047",
    name: "ADR-03=ペンデュラムフィート",
    card_type: CardType::Digimon,
    form: Form::DReaper,
    colors: &[Color::White],
    level: CardNumber::ABSENT,
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::AA_DEFENSE_AGENT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [D-Reaper] in its traits and 1 [ADR-02 Searcher] among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキを上から3枚オープンする。その中の特徴に「デ・リーパー」を持つカードと「ADR-02=サーチャー」1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「數碼死神」特徵的卡片和「ADR-02=搜索者」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“数码死神”特征的卡牌和1张“ADR-02=搜索者”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SEARCHER: CardDef = CardDef {
        number: "ADR-02=サーチャー",
        name: "ADR-02=サーチャー",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::INTEL_ACQUISITION_AGENT],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };
    static DREAPER: CardDef = CardDef {
        number: "T-DR",
        name: "ゴクモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TEST_SOME_AGENT],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Reveal 3: add the [ADR-02 Searcher] AND a distinct [D-Reaper] card, filler to deck bottom.
    #[test]
    fn adds_searcher_and_dreaper() {
        let reg = Registry::new(vec![&CARD, &SEARCHER, &DREAPER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX2-047".into()];
        // tail = top: revealed top 3 = SEARCHER(o0), DREAPER(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-DR".into(), "ADR-02=サーチャー".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // ONE window: the searcher role takes option 0, the D-Reaper role option 1.
        assert_eq!(
            e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"ADR-02=サーチャー".to_string()),
            "searcher added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DR".to_string()),
            "d-reaper card added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "filler to deck bottom"
        );
    }
}
