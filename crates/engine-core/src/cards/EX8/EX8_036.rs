//! EX8-036 SkullMammothmon（スカルマンモン） — Digimon / Yellow·Purple / Lv.6 / DP 11000 / play 11 / Mega / Vaccine /
//!   [Undead]/[NSo].
//! Digivolve: Yellow/Purple Lv.5: Cost 3 (§4-24 two single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[NSo] trait: Cost 3.
//! [Effect]
//!   [When Digivolving] You may play 1 [NSo] trait Digimon card with a play cost of 5 or less from
//!     your hand or trash without paying the cost.
//!   [On Deletion] ＜Recovery +1 ≪Deck≫＞ (Place the top card of your deck as your top security card.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! - digivolve: printed Yellow/Purple Lv.5 line = §4-24 colour OR → two single-colour lines; the SDC
//!   trait line "Lv.5 w/[NSo] trait: Cost 3" = a trait-gated line (no colour).
//! - effect[0] `[When Digivolving]`: a "you may play 1 …" clause → labeled yes/no gate then a labeled
//!   pick over ≤5-cost [NSo]-trait Digimon in HAND OR TRASH, played free
//!   (`common::play_one_card_from_zones_gated` over `[Zone::Hand, Zone::Trash]`, which carries the
//!   prompts and zone-tags a card present in both).
//! - effect[1] `[On Deletion]` (self-trigger): ＜Recovery +1 ≪Deck≫＞ = `Op::ToSecurityFromDeck{ n: 1 }`
//!   for the controller — UNCONDITIONAL.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_036::PLAY_GATE;

/// "1 [NSo] trait Digimon card with a play cost of 5 or less": a Digimon with the [NSo] trait and a
/// printed play cost ≤5.
fn nso_digimon_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_play_cost_at_most(5)
        && crate::card_query::catalog::ex8_036::TRAIT_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: you may play 1 ≤5-cost [NSo] Digimon from hand OR trash for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand, Zone::Trash], nso_digimon_le5, &PLAY_GATE)
}

/// `[On Deletion]`: ＜Recovery +1 ≪Deck≫＞ — place the deck top as the top security card.
fn on_deletion_recovery(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-036",
    name: "スカルマンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        // §4-24: the printed Yellow/Purple Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.5 w/[NSo] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["NSo"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNDEAD, crate::TypeTrait::NSO],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Recovery +1 ≪Deck≫＞",
                "【消滅時】≪リカバリー+1《デッキ》≫",
                "【消滅時】《復活+1《卡組》》",
                "【消灭时】《恢复+1〈卡组〉》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 [NSo] trait Digimon card with a play cost of 5 or less from your hand or trash without paying the cost.",
                "【進化時】自分の手札/トラッシュから、特徴に「NSo」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌/廢卡區中，1張擁有「NSo」特徵登場消耗值5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“NSo”特征且登场费用不高于5的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_recovery(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // [NSo]-trait Lv.5 source (also the trait SDC source).
    static NSO5: CardDef = CardDef {
        number: "T-NSO5",
        name: "ヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // A ≤5-cost [NSo] Digimon for the free play (from trash).
    static NSO_SMALL: CardDef = CardDef {
        number: "T-NSOS",
        name: "デビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: free play of a ≤5-cost [NSo] Digimon FROM TRASH.
    #[test]
    fn when_digivolving_plays_nso_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &NSO5, &NSO_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-NSO5"])); // an NSo Lv.5 source
        g.players[0].hand = vec!["EX8-036".into()];
        g.players[0].trash = vec!["T-NSOS".into()]; // the free-play candidate lives in trash
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("T-NSOS")),
            "the ≤5-cost [NSo] Digimon entered from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-NSOS"),
            "it left the trash"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 3,
            "digivolve cost 3; play was free"
        );
    }

    // [On Deletion]: SkullMammothmon (11000) attacks a suspended 13000, dies ⇒ ＜Recovery +1 ≪Deck≫＞.
    #[test]
    fn on_deletion_recovers() {
        let reg = Registry::new(vec![&CARD, &NSO5, &FOE, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-NSO5", "EX8-036"]));
        g.players[0].deck = vec!["T-JUNK".into(); 3];
        g.players[0].security = vec!["T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"])); // suspended 13000
        g.players[1].battle[0].suspended = true;
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.is_empty(),
            "SkullMammothmon was deleted in battle"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1 ≪Deck≫＞ added a security card"
        );
    }
}
