//! BT16-086 Hacker Judge（ハッカー・ジャッジ） — Tamer / Yellow / play 4 / [Abadin Electronics]. ＜Mind Link＞ (§16-28).
//! [Effect] [Security] Play this card without paying the cost.
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Main] ＜Mind Link＞ with 1 of your Digimon with [Pulsemon] in its text. (Place this Tamer as
//!     that Digimon's bottom digivolution card if there are no Tamer cards in its digivolution cards.)
//!   (Rule) Name: Also treated as [Leon Alexander].
//! [Inherited] [All Turns] While this Digimon has [Pulsemon] in its text, it gains ＜Blocker＞ and ＜Barrier＞.
//!   [End of All Turns] You may play 1 [Hacker Judge] from this Digimon's digivolution cards without
//!     paying the cost.
//! [Security] (the [Security] above)
//! Q&A: Q2679 — the [End of All Turns] un-link plays THIS card itself from under the host.

use crate::card_query::catalog::bt16_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_086::LINK_PICK;
use crate::decision::prompt::catalog::bt16_086::UNLINK_GATE;
use crate::decision::prompt::catalog::bt16_086::UNLINK_PICK;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn mind_link_main(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Candidates: your Digimon that (a) have [Pulsemon] in their text AND (b) have NO Tamer under them.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            crate::card_query::catalog::bt16_086::TEXT_PULSEMON.matches_top(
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

/// Inherited `[All Turns]`: while the carrier has [Pulsemon] in its text, grant ＜Blocker＞ + ＜Barrier＞.
fn inherited_grant_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|card| crate::card_query::catalog::bt16_086::TEXT_PULSEMON.matches(&card))
}

/// §2-3-1-2: the face names 「ハッカー・ジャッジ」, so a card TREATED AS that name by a (Rule) line
/// qualifies too — the referrer is this card.
fn is_hacker_judge(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// Inherited `[End of All Turns]` un-link: gate yes/no, then the player picks the named Tamer
/// among the host's digivolution cards and it is played back as a Tamer (free). `ctx.self_iid`
/// is the HOST (the carrier instance).
fn unlink(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !any_under_card(ctx, host.clone(), is_hacker_judge) {
        return Ok(Outcome::Nothing); // no such Tamer among this host's digivolution cards
    }
    ctx.activate_selection(&UNLINK_GATE, |ctx| {
        let Some(card) = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_cards_where_prompt(&host, is_hacker_judge, 1, 1, &UNLINK_PICK)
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
    number: "BT16-086",
    name: "ハッカー・ジャッジ",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::ABADIN_ELECTRONICS],
    also_named: &["レオン アレクサンダー"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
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
                "[End of All Turns] You may play 1 [Hacker Judge] from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン終了時】このデジモンの進化元から、「ハッカー・ジャッジ」1枚をコストを支払わずに登場できる。",
                "【雙方回合結束時】從此數碼寶貝的進化元中，1張「駭客・審判」不需耗費消耗值即可登場。",
                "【双方的回合结束时】可以从此数码宝贝的进化源中，不支付费用登场1张“黑客・审判”。",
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
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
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
        // [End of All Turns] = the two-effect idiom (both inherited).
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

    // A Pulsemon-line Digimon (its NAME lacks "Pulsemon" but its text references it — by-number fact).
    static PULSE_TEXT: CardDef = CardDef {
        number: "BT16-043", // Runnermon — a BT16 Pulsemon-text family member
        name: "ランナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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

    // [Main] ＜Mind Link＞: place the Tamer under a [Pulsemon]-text host → the host gains ＜Blocker＞+＜Barrier＞.
    #[test]
    fn mind_link_places_under_pulsemon_text_host_and_grants_keywords() {
        let reg = Registry::new(vec![&CARD, &PULSE_TEXT]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT16-043"])); // the [Pulsemon]-text host
        g.players[0].battle.push(inst(2, &["BT16-086"])); // the ＜Mind Link＞ Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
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
            vec!["BT16-086".to_string(), "BT16-043".to_string()],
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
        g.players[0].battle.push(inst(2, &["BT16-086"]));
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

    // [End of All Turns]: the un-link plays this Tamer back from under the host (Q2679).
    #[test]
    fn end_of_turn_unlinks_tamer_back() {
        let reg = Registry::new(vec![&CARD, &PULSE_TEXT]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT16-086", "BT16-043"])); // pre-linked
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
            vec!["BT16-043".to_string()],
            "the host's under-Tamer was removed"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["BT16-086".to_string()])
            .expect("the un-linked Tamer re-entered");
        assert!(
            reg.get(played.stack_top().unwrap())
                .is_some_and(|d| d.card_type == CardType::Tamer),
            "it re-entered as a Tamer instance"
        );
        assert_eq!(
            c.players[0].battle.len(),
            battle_before + 1,
            "battle count +1 (the un-linked Tamer)"
        );
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0; // ≤2
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT16-086"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3 from ≤2");
    }

    #[test]
    fn also_named_leon_alexander() {
        assert!(crate::test_name_is(&CARD, "レオン アレクサンダー"));
        assert!(crate::test_name_is(&CARD, "ハッカー・ジャッジ"));
    }

    // box0 [Security]: revealed on security, played for free.
    #[test]
    fn security_plays_for_free() {
        static OPP_ATTACKER: CardDef = CardDef {
            number: "T-OPP2",
            name: "Oppattacker",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OPP2"])); // attacker
        g.players[1].security = vec!["BT16-086".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT16-086".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
    }

    // box4 [Inherited][End of Opponent's Turn]: the un-link plays this Tamer back from under the host
    // when the OPPONENT's turn ends (the second registration of `unlink`, not box3's own-turn one).
    #[test]
    fn end_of_opponent_turn_unlinks_tamer_back() {
        let reg = Registry::new(vec![&CARD, &PULSE_TEXT]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn, about to end
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT16-086", "BT16-043"])); // pre-linked
        let battle_before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // p1 passes → p1's turn ends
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
            vec!["BT16-043".to_string()],
            "the host's under-Tamer was removed"
        );
        assert_eq!(
            c.players[0].battle.len(),
            battle_before + 1,
            "battle count +1 (the un-linked Tamer)"
        );
    }
    /// §4-23-2: a Digimon's text is its TOP card's. [Pulsemon] printed on a BURIED digivolution
    /// card is that card's text, so this card's gate does not see it; the same card on top does.
    #[test]
    fn a_buried_text_card_is_not_the_digimons_text() {
        let reg = Registry::new(vec![&CARD, &PULSE_TEXT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-043", "T-PLAIN"]));
        g.players[0].battle.push(inst(2, &["T-PLAIN", "BT16-043"]));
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
    // A DIFFERENT card treated as 「ハッカー・ジャッジ」 by a (Rule) line — §2-3-1-2 makes it a second
    // candidate for the un-link, which asks about a NAME and not about this card's number.
    static ALIAS: CardDef = CardDef {
        number: "T-ALIAS86H",
        name: "Aliasmon86H",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        also_named: &["ハッカー・ジャッジ"],
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO cards named 「ハッカー・ジャッジ」 among the host's digivolution
    // cards the un-link's card is a CHOSEN one. Slot 0 holds a non-qualifying card, so the
    // second candidate is the THIRD slot — an answer read as a slot index takes the wrong card.
    #[test]
    fn the_player_chooses_which_named_tamer_the_unlink_plays() {
        let reg = Registry::new(vec![&CARD, &PULSE_TEXT, &PLAIN, &ALIAS]);
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["T-PLAIN", "BT16-086", "T-ALIAS86H", "BT16-043"]));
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
            vec!["BT16-086".to_string(), "T-ALIAS86H".to_string()],
            "both cards with that name were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ALIAS86H".to_string()]),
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
                "BT16-086".to_string(),
                "BT16-043".to_string()
            ]),
            "the candidate the player did NOT choose stayed under the host"
        );
    }
}
