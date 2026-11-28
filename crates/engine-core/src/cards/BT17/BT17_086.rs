//! BT17-086 Leon Alexander（レオン アレクサンダー） — Tamer / Yellow / play 3 / [Abadin Electronics]. ＜Mind Link＞ (§16-28).
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Start of Your Main Phase] If you have a Digimon with [Pulsemon] in its text, gain 1 memory.
//!   [Main] ＜Mind Link＞ with 1 of your Digimon with [Pulsemon] in its text. (Place this Tamer as
//!     that Digimon's bottom digivolution card if there are no Tamer cards in its digivolution cards.)
//! [Inherited]
//!   [All Turns] While this Digimon has [Pulsemon] in its text, it gains ＜Blocker＞ and ＜Barrier＞.
//!   [End of All Turns] You may play 1 [Leon Alexander] from this Digimon's digivolution cards without
//!     paying the cost.
//! [Security] (the [Security] above)
//! Q&A:
//!   Q2869 — the [End of All Turns] un-link CAN play THIS card itself (Leon) when it's in a Digimon's
//!     digivolution cards (the un-link plays the buried Leon back as a Tamer).

use crate::card_query::catalog::bt17_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_086::LINK_PICK;
use crate::decision::prompt::catalog::bt17_086::UNLINK_GATE;
use crate::decision::prompt::catalog::bt17_086::UNLINK_PICK;

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let has = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            crate::card_query::catalog::bt17_086::TEXT_PULSEMON.matches_top(
                ctx.game,
                ctx.registry,
                iid,
            )
        });
    if !has {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn mind_link_main(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            crate::card_query::catalog::bt17_086::TEXT_PULSEMON.matches_top(
                ctx.game,
                ctx.registry,
                iid,
            ) && !crate::host_has_tamer_under(ctx.game, ctx.registry, iid)
        })
        .collect();
    let Some(host) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &LINK_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MindLink { tamer: me, host }]))
}

/// Inherited `[All Turns]`: while the carrier has [Pulsemon] in its text (§4-23-2: its TOP card's
/// print) → ＜Blocker＞+＜Barrier＞.
fn inherited_grant_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|card| crate::card_query::catalog::bt17_086::TEXT_PULSEMON.matches(&card))
}

/// §2-3-1-2: the face names 「レオン アレクサンダー」, so a card TREATED AS that name by a (Rule) line
/// qualifies too — the referrer is this card.
fn is_leon_alexander(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

fn unlink(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !any_under_card(ctx, host.clone(), is_leon_alexander) {
        return Ok(Outcome::Nothing); // no such Tamer among this host's digivolution cards
    }
    ctx.activate_selection(&UNLINK_GATE, |ctx| {
        let Some(card) = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_cards_where_prompt(&host, is_leon_alexander, 1, 1, &UNLINK_PICK)
                .map(|cards| cards.first().cloned()),
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsTamer {
            card,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-086",
    name: "レオン アレクサンダー",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::ABADIN_ELECTRONICS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a Digimon with [Pulsemon] in its text, gain 1 memory.",
                "【自分のメインフェイズ開始時】「パルスモン」の記述がある自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方有記載「脈衝獸」的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方的场上存在记述有“脉冲兽”的数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Mind Link＞ with 1 of your Digimon with [Pulsemon] in its text. (Place this Tamer as that Digimon's bottom digivolution card if there are no Tamer cards in its digivolution cards.)",
                "【メイン】「パルスモン」の記述がある自分のデジモン1体に≪マインドリンク≫（このテイマーを、進化元にテイマーカードが無いそのデジモンの進化元の下に置く）。",
                "【主要】與我方1隻有記載「脈衝獸」的數碼寶貝《意識連結》（將此馴獸師放置在進化元中沒有馴獸師卡的數碼寶貝的進化元下面）。",
                "【主要】与我方1只记述有“脉冲兽”的数码宝贝《意识链接》（将此驯兽师置于该进化源中没有驯兽师卡牌的数码宝贝的进化源最下方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-2",
            registrations: &[3, 4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of All Turns]",
                "【お互いのターン終了時】",
                "【雙方回合結束時】",
                "【双方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of All Turns] You may play 1 [Leon Alexander] from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン終了時】このデジモンの進化元から、「レオン アレクサンダー」1枚をコストを支払わずに登場できる。",
                "【雙方回合結束時】從此數碼寶貝的進化元中，1張「列昂・亞歷山大」不需耗費消耗值即可登場。",
                "【双方的回合结束时】可以从此数码宝贝的进化源中，不支付费用登场1张“列昂·亚历山大”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mind_link_main(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unlink(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unlink(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_grant_condition,
            grants: &[
                Modifier::Keyword(Property::Blocker),
                Modifier::Keyword(Property::Barrier),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Digimon whose NAME contains [Pulsemon] → "has [Pulsemon] in its text" (name-contains arm).
    static PULSE: CardDef = CardDef {
        number: "T-PULSE",
        name: "パルスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // [Start of Your Main Phase]: control a [Pulsemon]-text Digimon → +1 memory.
    #[test]
    fn start_of_main_gains_memory() {
        let reg = Registry::new(vec![&CARD, &PULSE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-086"]));
        g.players[0].battle.push(inst(2, &["T-PULSE"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory - before,
            1,
            "+1 memory (have a [Pulsemon]-text Digimon)"
        );
    }

    // [Main] ＜Mind Link＞: place the Tamer under a [Pulsemon]-text host → host gains ＜Blocker＞+＜Barrier＞.
    #[test]
    fn mind_link_places_under_pulsemon_host_and_grants_keywords() {
        let reg = Registry::new(vec![&CARD, &PULSE]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-PULSE"])); // host
        g.players[0].battle.push(inst(2, &["BT17-086"])); // the ＜Mind Link＞ Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Tamer left the battle area"
        );
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack(),
            vec!["BT17-086".to_string(), "T-PULSE".to_string()],
            "the Tamer is the host's bottom digivolution card"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "host gained ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Barrier),
            "host gained ＜Barrier＞"
        );
    }

    // A non-[Pulsemon]-text Digimon is not a legal ＜Mind Link＞ host.
    #[test]
    fn mind_link_refuses_non_pulsemon_host() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-PLAIN"]));
        g.players[0].battle.push(inst(2, &["BT17-086"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Tamer stayed (no legal host)"
        );
    }

    // [End of All Turns]: the un-link plays this Tamer back from under the host (Q2869).
    #[test]
    fn end_of_turn_unlinks_tamer_back() {
        let reg = Registry::new(vec![&CARD, &PULSE]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-086", "T-PULSE"])); // pre-linked
        let battle_before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)), // un-link yes
            };
        }
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack(),
            vec!["T-PULSE".to_string()],
            "the host's under-Tamer was removed"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["BT17-086".to_string()])
            .expect("the un-linked Tamer re-entered");
        assert!(
            reg.get(played.stack_top().unwrap())
                .is_some_and(|d| d.card_type == CardType::Tamer),
            "it re-entered as a Tamer instance"
        );
        assert_eq!(
            c.players[0].battle.len(),
            battle_before + 1,
            "battle count +1"
        );
    }

    // box4 [End of Opponent's Turn] (same handler as box3 [End of All Turns] via the opponent-turn
    // `When`): the un-link fires when the OPPONENT's turn ends too.
    #[test]
    fn end_of_opponent_turn_unlinks_tamer_back() {
        let reg = Registry::new(vec![&CARD, &PULSE]);
        let mut g = game();
        g.turn = 1; // the opponent's turn is ending
        g.players[0].battle.push(inst(1, &["BT17-086", "T-PULSE"])); // pre-linked, owned by p0
        let battle_before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)), // un-link yes
            };
        }
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack(),
            vec!["T-PULSE".to_string()],
            "the host's under-Tamer was removed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT17-086".to_string()]),
            "the un-linked Tamer re-entered"
        );
        assert_eq!(
            c.players[0].battle.len(),
            battle_before + 1,
            "battle count +1"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT17-086".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-086")),
            "Leon was played from security for free"
        );
    }
    /// §4-23-2: a Digimon's text is its TOP card's. [Pulsemon] printed on a BURIED digivolution
    /// card is that card's text, so this card's gate does not see it; the same card on top does.
    #[test]
    fn a_buried_text_card_is_not_the_digimons_text() {
        let reg = Registry::new(vec![&CARD, &PULSE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PULSE", "T-PLAIN"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN", "T-PULSE"]));
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::Pulsemon).matches_top(
                crate::state::Board::full(&g, 0),
                &reg,
                1
            ),
            "buried only — that text belongs to the digivolution card"
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Pulsemon).matches_top(
                crate::state::Board::full(&g, 0),
                &reg,
                2
            ),
            "the top prints it"
        );
    }

    // §15-10 / §15-11-1: with TWO cards named 「レオン アレクサンダー」 among the host's digivolution
    // cards the un-link's card is a CHOSEN one. Slot 0 holds a non-qualifying card, so the
    // second candidate is the THIRD slot — an answer read as a slot index takes the wrong card.
    #[test]
    fn the_player_chooses_which_named_tamer_the_unlink_plays() {
        let reg = Registry::new(vec![&CARD, &PULSE, &PLAIN, &ALIAS]);
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["T-PLAIN", "BT17-086", "T-ALIAS86L", "T-PULSE"]));
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    candidates = options.clone();
                    e.answer_choice(Answer::Indices(vec![1])) // the SECOND candidate
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            candidates,
            vec!["BT17-086".to_string(), "T-ALIAS86L".to_string()],
            "both cards with that name were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ALIAS86L".to_string()]),
            "the digivolution card the player chose is the one that was played"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec![
                "T-PLAIN".to_string(),
                "BT17-086".to_string(),
                "T-PULSE".to_string()
            ]),
            "the candidate the player did NOT choose stayed under the host"
        );
    }
    // A DIFFERENT card treated as 「レオン アレクサンダー」 by a (Rule) line — §2-3-1-2 makes it a second
    // candidate for the un-link, which asks about a NAME and not about this card's number.
    static ALIAS: CardDef = CardDef {
        number: "T-ALIAS86L",
        name: "Aliasmon86L",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        also_named: &["レオン アレクサンダー"],
        ..CardDef::EMPTY
    };
}
