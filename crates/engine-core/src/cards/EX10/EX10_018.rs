//! EX10-018 Astamon（アスタモン） — Digimon / Green·Purple / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus /
//!   [Wizard].
//! Digivolve: Green·Purple Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Psychemon]: Cost 5 / Lv.4 w/＜Save＞ in text: Cost 3.
//! [Effect]
//!   ＜Fortitude＞ (When this Digimon would leave the battle area other than in battle or by trashing
//!     digivolution cards, return it. Then, trash this Digimon's top digivolution card.)
//!   [On Play] [When Digivolving] You may play 1 play cost 4 or lower card with ＜Save＞ in its text from
//!     under your Tamers without paying the cost.
//! [Inherited]
//!   ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in battle, it checks
//!     security before the attack ends.)
//! [Security] (none)
//!
//! Q&A references: Q5050.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_018::PLAY_GATE;
use crate::decision::prompt::catalog::ex10_018::PLAY_PICK;

/// A ≤4-play-cost card with ＜Save＞ in its text (the under-Tamer free-play target). Reads the PRINTED
/// play cost (an under-Tamer card has no field instance) and the printed-fact `prints_save`.
fn save_le4(d: LiveCard<'_>) -> bool {
    // §9-1-1: an Option card is USED, never PLAYED, so 「…を登場できる」 cannot reach one.
    d.is_play_cost_at_most(4)
        && crate::card_query::catalog::ex10_018::SAVE_TEXT.matches(&d)
        && !d.is_option_card()
}

/// The controller's ＜Save＞-text ≤4-cost cards stored UNDER their Tamers, as `(tamer_iid, stack_idx)`.
fn under_tamer_save_le4(ctx: &Ctx) -> Vec<(Iid, usize)> {
    let mut out = Vec::new();
    for inst in ctx.game.battle(ctx.controller) {
        let is_tamer =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !is_tamer {
            continue;
        }
        // Cards BELOW the Tamer top (stack_idx + 1 < len) that pass the predicate.
        for (stack_idx, d) in inst.under_cards(ctx.registry) {
            if save_le4(d) {
                out.push((inst.iid(), stack_idx));
            }
        }
    }
    out
}

/// `[On Play][When Digivolving]`: you may play 1 ≤4-cost ＜Save＞-text card from under your Tamers free.
fn play_save_from_under_tamer(ctx: &ActivationCtx) -> RunResult {
    let cands = under_tamer_save_le4(ctx);
    // Single optional "you may play 1 …": labeled yes/no gate first (skip if no candidate), then pick.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::UnderTamer,
                ctx.choose_under_locations_prompt(&cands, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderTamerCardAsDigimon {
            card,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "EX10-018",
    name: "アスタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Green·Purple Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC line 1: [Psychemon] bare-bracket exact name, cost 5.
        DigivolveReq {
            name_exact: Some("サイケモン"),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // SDC line 2: Lv.4 w/＜Save＞ in text, cost 3 (colourless, prints_save-gated).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    properties: &[Property::Fortitude],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] You may play 1 play cost 4 or lower card with ＜Save＞ in its text from under your Tamers without paying the cost.",
            "【登場時】【進化時】自分のテイマーの下から、≪セーブ≫の記述がある登場コスト4以下のカード1枚をコストを支払わずに登場できる。",
            "【登場時】【進化時】從我方馴獸師下面，1張有記載《儲存》登場消耗值4以下的卡片不需耗費消耗值即可登場。",
            "【登场时】【进化时】可以从我方驯兽师的下方，不支付费用登场1张记述有《保存》且登场费用不高于4的卡牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_save_from_under_tamer(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_save_from_under_tamer(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // [Inherited] ＜Piercing＞ — live while this card is a digivolution card.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // §9-1-1: an Option card is USED, never PLAYED — 「…を登場できる」 cannot reach BT12-109, which
    // has the ＜Save＞ text and costs 0.
    #[test]
    fn the_free_play_skips_an_option() {
        let option = crate::cards::card("BT12-109").expect("BT12-109");
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Save).matches(option)
                && option.is_play_cost_at_most(4)
        );
        assert!(!save_le4(LiveCard::loose(option)));
        let digimon = crate::cards::card("BT12-014").expect("BT12-014");
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(digimon));
    }

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ≤4-cost ＜Save＞-text Digimon (a valid under-Tamer play target).
    static SAVE3: CardDef = CardDef {
        number: "T-SAVE3",
        name: "Save3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        prints_save: true,
        ..CardDef::EMPTY
    };
    // A ＜Save＞-text card that is TOO expensive (cost 5 → not a target).
    static SAVE5: CardDef = CardDef {
        number: "T-SAVE5",
        name: "Save5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        prints_save: true,
        ..CardDef::EMPTY
    };
    // A ≤4-cost card WITHOUT ＜Save＞ (not a target).
    static NOSAVE: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Green Lv.4 digivolve source (for the [When Digivolving] engine test).
    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.colors, &[Color::Green, Color::Purple]);
        assert!(CARD.properties.contains(&Property::Fortitude));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("サイケモン") && r.cost == 5),
            "SDC [Psychemon]:5 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.prints_save && r.level == Some(4) && r.cost == 3),
            "SDC Lv.4 w/＜Save＞:3 line"
        );
        assert!(
            CARD.persistent
                .iter()
                .any(|p| matches!(p.active_at, ActiveAt::Inherited)),
            "inherited ＜Piercing＞ grant"
        );
    }

    // The candidate predicate admits only ≤4-cost ＜Save＞-text cards.
    #[test]
    fn candidate_predicate() {
        assert!(
            save_le4(LiveCard::loose(&SAVE3)),
            "a ≤4-cost ＜Save＞ card qualifies"
        );
        assert!(
            !save_le4(LiveCard::loose(&SAVE5)),
            "a >4-cost ＜Save＞ card does not"
        );
        assert!(
            !save_le4(LiveCard::loose(&NOSAVE)),
            "a ≤4-cost non-＜Save＞ card does not"
        );
    }

    // Inherited ＜Piercing＞: while Astamon is a digivolution card, the carrier gains ＜Piercing＞.
    #[test]
    fn inherited_piercing_grants_keyword() {
        let reg = Registry::new(vec![&CARD, &NOSAVE]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-018", "T-NOSAVE"])); // Astamon UNDER a Digimon
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the carrier gains ＜Piercing＞ from the inherited box"
        );
    }

    // [On Play] engine-driven: accept the gate and play the ≤4-cost ＜Save＞ card stored under a
    // Tamer for free. REVERT-PROOF for BOTH predicate clauses: the Tamer also stores a >4-cost
    // ＜Save＞ card and a ≤4-cost NON-＜Save＞ card, and the pick is asserted to OFFER neither —
    // dropping either clause of `save_le4` widens the offered list and reddens this test. (Asserting
    // only on the board afterwards would not: index 0 stays the same card either way.)
    #[test]
    fn on_play_engine_plays_save_card_free_from_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &SAVE3, &SAVE5, &NOSAVE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // above the play cost (7)
        g.next_iid = 100;
        g.players[0].hand = vec!["EX10-018".into()];
        // Under one Tamer: a ≤4 ＜Save＞ card (qualifies), a >4 ＜Save＞ card (too expensive) and a
        // ≤4 card without ＜Save＞ (wrong text).
        g.players[0]
            .battle
            .push(inst(1, &["T-SAVE3", "T-SAVE5", "T-NOSAVE", "T-TAM"]));
        let mut e = Engine::new(g, &reg);
        let mut offered: Vec<CardId> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
            |d| {
                if let DecisionKind::ChooseCards { options, .. } = d.kind.selection_kind() {
                    offered = options.clone();
                }
            },
        );
        assert_eq!(
            offered,
            vec!["T-SAVE3".to_string()],
            "only the ≤4-cost ＜Save＞-text card under the Tamer is a candidate — the >4-cost \
             ＜Save＞ card and the ≤4-cost non-＜Save＞ card are EXCLUDED, not merely unchosen"
        );
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Tamer is still on the board");
        assert_eq!(
            tamer.stack(),
            vec![
                "T-SAVE5".to_string(),
                "T-NOSAVE".to_string(),
                "T-TAM".to_string()
            ],
            "the ≤4 ＜Save＞ card was removed from under the Tamer, the non-candidates stayed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SAVE3")),
            "the ≤4 ＜Save＞ card entered the field as a new Digimon, played for free"
        );
    }

    // Declining the activation gate plays nothing at all — the candidate under the Tamer stays put
    // and no new Digimon enters. (restored; the rewrite kept only the accepting path.)
    #[test]
    fn on_play_declined_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &TAMER, &SAVE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["EX10-018".into()];
        g.players[0].battle.push(inst(1, &["T-SAVE3", "T-TAM"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Tamer is still on the board");
        assert_eq!(
            tamer.stack(),
            vec!["T-SAVE3".to_string(), "T-TAM".to_string()],
            "declining the gate leaves the ＜Save＞ card under the Tamer"
        );
        assert_eq!(
            c.players[0].battle.len(),
            2,
            "only Astamon itself and the Tamer are on the board — nothing was played for free"
        );
    }

    // [When Digivolving] engine-driven: the same shared body, reached via a real digivolve.
    #[test]
    fn when_digivolving_engine_plays_save_card_free_from_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &SAVE3, &SAVE5, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // above the digivolve cost (4)
        g.next_iid = 100;
        g.players[0].hand = vec!["EX10-018".into()];
        g.players[0].battle.push(inst(2, &["T-SRC4"])); // Green Lv.4 digivolve source
        g.players[0]
            .battle
            .push(inst(1, &["T-SAVE3", "T-SAVE5", "T-TAM"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let digivolved = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the digivolved instance is still on the board");
        assert_eq!(
            digivolved.stack(),
            vec!["T-SRC4".to_string(), "EX10-018".to_string()],
            "Astamon digivolved on top of the Green Lv.4 source"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SAVE3")),
            "the ≤4 ＜Save＞ card entered the field as a new Digimon via [When Digivolving]"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
