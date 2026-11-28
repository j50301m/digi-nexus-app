//! BT20-089 Code Cracker Fang & Hacker Judge（クラッカー・ファング＆ハッカー・ジャッジ） — Tamer / Purple·Yellow / play cost 4 /
//!   [SoC]·[Abadin Electronics]·[SEEKERS].
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [All Turns] When any of your Digimon are played or digivolve, you may ＜Mind Link＞ with 1 of your
//!     Digimon with [Pulsemon] in its text or the [SoC] or [SEEKERS] trait. (Place this Tamer as that
//!     Digimon's bottom digivolution card if there are no Tamer cards in its digivolution cards.)
//!   (Rule) Name: Also treated as [Eiji Nagasumi]/[Leon Alexander].
//! [Inherited]
//!   [All Turns] This Digimon with [Pulsemon] in its text or the [SoC] or [SEEKERS] trait gains
//!     ＜Alliance＞, ＜Piercing＞ and ＜Barrier＞.
//!   [End of All Turns] You may play 1 [Eiji Nagasumi] from this Digimon's digivolution cards without
//!     paying the cost.
//! [Security] (the [Security] above)
//! Q&A:
//!   Q4430 — "[Pulsemon] in its text" = name/traits/effects/inherited/(Rule)/digivolve/DNA/DigiXros/etc
//!     include that text.
//!   Q5555 — the [End of All Turns] CAN play THIS card itself (a buried [Eiji Nagasumi] alias) from a
//!     Digimon's digivolution cards.

use crate::card_query::catalog::bt20_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_089::LINK_GATE;
use crate::decision::prompt::catalog::bt20_089::LINK_PICK;
use crate::decision::prompt::catalog::bt20_089::UNLINK_GATE;
use crate::decision::prompt::catalog::bt20_089::UNLINK_PICK;

/// The ＜Mind Link＞ host predicate: the carrier has [Pulsemon] in its text (§4-23-2: its TOP
/// card's print), OR its TOP has the
/// [SoC] or [SEEKERS] trait.
fn host_matches<'g, B: ScopedBoardRead<'g>>(
    game: B,
    registry: impl RegistryRead<'g>,
    iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> bool {
    let registry = registry.read_registry();

    if crate::card_query::catalog::bt20_089::TEXT_PULSEMON.matches_top(game, registry, iid.borrow())
    {
        return true;
    }
    top_card_def(game, registry, iid).is_some_and(|d| {
        crate::card_query::catalog::bt20_089::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt20_089::TRAIT_EXACT_2.matches(&d)
    })
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    // "If your opponent has a Digimon, gain 1 memory."
    let opp_has = !ctx.all_digimons(Filter::opponent_digimon()).is_empty();
    if !opp_has {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn mind_link_on_play_or_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "any of YOUR Digimon are played or digivolve" — scope to the controller's own play/digivolve.
    // (The host is freely chosen below, so only the OWNERSHIP of the trigger matters here.)
    let own_trigger = match &ctx.event {
        Event::CardsPlayed { .. } => ctx
            .event
            .digimon_plays()
            .any(|play| play.player == ctx.controller),
        // a digivolution on the controller's instance (the WhenYouDigivolve same-side sweep).
        Event::Digivolved { iid, .. } => {
            crate::find_instance(ctx.game, iid.clone()).is_some_and(|(o, _)| o == ctx.controller)
        }
        _ => false,
    };
    if !own_trigger {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            host_matches(ctx.game, ctx.registry, iid)
                && !crate::host_has_tamer_under(ctx.game, ctx.registry, iid)
        })
        .collect();
    // "you may" → labeled yes/no gate then a mandatory host pick (skip if nothing legal).
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let Some(host) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &LINK_PICK)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MindLink { tamer: me, host }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[All Turns]`: while the carrier matches the predicate → ＜Alliance＞ + ＜Piercing＞ + ＜Barrier＞.
fn inherited_grant_condition(pctx: &PersistentCtx) -> bool {
    pctx.self_iid
        .clone()
        .as_ref()
        .is_some_and(|iid| host_matches(pctx.game, pctx.registry, iid))
}

/// §2-3-1-2: the face names 「永住瑛士」, so a card TREATED AS that name by a (Rule) line
/// qualifies too — the referrer is this card.
fn is_eiji_nagasumi(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// Inherited `[End of All Turns]`: play 1 buried [Eiji Nagasumi]-alias card from under the host as a
/// Tamer, for free (Q5555 — may be THIS card). `ctx.self_iid` is the HOST (carrier instance).
fn unlink(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !any_under_card(ctx, host.clone(), is_eiji_nagasumi) {
        return Ok(Outcome::Nothing); // no buried [Eiji Nagasumi] under this host
    }
    ctx.activate_selection(&UNLINK_GATE, |ctx| {
        let Some(card) = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_cards_where_prompt(&host, is_eiji_nagasumi, 1, 1, &UNLINK_PICK)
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
    number: "BT20-089",
    name: "クラッカー・ファング＆ハッカー・ジャッジ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Yellow],
    play_cost: CardNumber::new(4),
    traits: &[
        crate::TypeTrait::SOC,
        crate::TypeTrait::ABADIN_ELECTRONICS,
        crate::TypeTrait::SEEKERS,
    ],
    also_named: &["永住瑛士", "レオン アレクサンダー"],
    effect_texts: &[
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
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
                "[End of All Turns] You may play 1 [Eiji Nagasumi] from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン終了時】このデジモンの進化元から、「永住瑛士」1枚をコストを支払わずに登場できる。",
                "【雙方回合結束時】從此數碼寶貝的進化元中，1張「永住瑛士」不需耗費消耗值即可登場。",
                "【双方的回合结束时】可以从此数码宝贝的进化源中，不支付费用登场1张“永住瑛士”。",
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
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Digimon are played or digivolve, you may ＜Mind Link＞ with 1 of your Digimon with [Pulsemon] in its text or the [SoC] or [SEEKERS] trait.",
                "【お互いのターン】自分のデジモンが登場/進化したとき、「パルスモン」の記述があるか特徴に「SoC」/「シーカーズ」を持つ自分のデジモン1体に≪マインドリンク≫できる。",
                "【雙方回合】我方數碼寶貝登場/進化時，可以與我方1隻有記載「脈衝獸」或擁有「SoC」/「追尋者」特徵的數碼寶貝《意識連結》。",
                "【双方的回合】当我方的数码宝贝登场/进化时，可以与我方1只记述有“脉冲兽”或拥有“SoC”/“SEEKERS”特征的数码宝贝《意识链接》。",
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
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mind_link_on_play_or_digivolve(ctx),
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
                Modifier::Keyword(Property::Alliance),
                Modifier::Keyword(Property::Piercing),
                Modifier::Keyword(Property::Barrier),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [SoC]-trait Digimon host (top-trait arm).
    static SOC: CardDef = CardDef {
        number: "T-SOC",
        name: "Socmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    // A [Pulsemon]-NAME Digimon → "has [Pulsemon] in its text" (name-contains arm), and a play trigger.
    static PULSE: CardDef = CardDef {
        number: "T-PULSE",
        name: "パルスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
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

    // [All Turns]: playing a Digimon offers ＜Mind Link＞ → place the Tamer under a [SoC] host, which then
    // gains ＜Alliance＞ + ＜Piercing＞ + ＜Barrier＞.
    #[test]
    fn play_triggers_mind_link_and_grants_keywords() {
        let reg = Registry::new(vec![&CARD, &SOC, &PLAIN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SOC"])); // the host
        g.players[0].battle.push(inst(2, &["BT20-089"])); // the ＜Mind Link＞ Tamer
        g.players[0].hand = vec!["T-PLAIN".into()]; // a Digimon to play (the trigger)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
            "the Tamer left the battle area (linked)"
        );
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack(),
            vec!["BT20-089".to_string(), "T-SOC".to_string()],
            "the Tamer is the host's bottom digivolution card"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Alliance),
            "host gained ＜Alliance＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "host gained ＜Piercing＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Barrier),
            "host gained ＜Barrier＞"
        );
    }

    // No matching host → the play does not consume the Tamer (REVERT-PROOF for host_matches).
    #[test]
    fn play_without_matching_host_keeps_tamer() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-PLAIN"])); // not a legal host
        g.players[0].battle.push(inst(2, &["BT20-089"]));
        g.players[0].hand = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Tamer stayed (no legal host)"
        );
    }

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-089"]));
        g.players[1].battle.push(inst(2, &["T-PLAIN"])); // the opponent's Digimon
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory - before,
            1,
            "+1 memory (opponent has a Digimon)"
        );
    }

    // [End of All Turns]: a buried [Eiji Nagasumi]-alias card (this card via also_named) plays back free.
    #[test]
    fn end_of_turn_unlinks_eiji_alias() {
        let reg = Registry::new(vec![&CARD, &SOC]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT20-089", "T-SOC"])); // pre-linked (this card is an Eiji alias)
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
            vec!["T-SOC".to_string()],
            "the buried Tamer was removed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT20-089".to_string()]),
            "the un-linked Tamer re-entered as a Tamer instance"
        );
        assert_eq!(
            c.players[0].battle.len(),
            battle_before + 1,
            "battle count +1"
        );
    }

    // box #0 [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-PLAIN"])); // attacker
        g.players[0].security = vec!["BT20-089".into()];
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
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT20-089".to_string()]),
            "the Tamer entered the field for free from security"
        );
    }

    // box #4 [End of Opponent's Turn]: a buried [Eiji Nagasumi]-alias card plays back free when the
    // OPPONENT's turn ends.
    #[test]
    fn end_of_opponent_turn_unlinks_eiji_alias() {
        let reg = Registry::new(vec![&CARD, &SOC]);
        let mut g = game();
        g.turn = 1; // p1 (the opponent, from this Tamer's owner p0's perspective) is active
        g.turn_count = 4;
        g.memory = -3; // memory on p1's (the turn player's) side — the turn hasn't already ended
        g.players[0].battle.push(inst(1, &["BT20-089", "T-SOC"])); // pre-linked (this card is an Eiji alias)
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
            vec!["T-SOC".to_string()],
            "the buried Tamer was removed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT20-089".to_string()]),
            "the un-linked Tamer re-entered as a Tamer instance"
        );
        assert_eq!(
            c.players[0].battle.len(),
            battle_before + 1,
            "battle count +1"
        );
    }

    #[test]
    fn also_named_eiji_and_leon() {
        assert!(crate::test_name_is(&CARD, "永住瑛士"));
        assert!(crate::test_name_is(&CARD, "レオン アレクサンダー"));
        assert!(crate::test_name_is(
            &CARD,
            "クラッカー・ファング＆ハッカー・ジャッジ"
        ));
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

    // §15-10 / §15-11-1: with TWO cards named 「永住瑛士」 among the host's digivolution
    // cards the un-link's card is a CHOSEN one. Slot 0 holds a non-qualifying card, so the
    // second candidate is the THIRD slot — an answer read as a slot index takes the wrong card.
    #[test]
    fn the_player_chooses_which_named_tamer_the_unlink_plays() {
        let reg = Registry::new(vec![&CARD, &SOC, &PLAIN, &ALIAS]);
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["T-PLAIN", "BT20-089", "T-ALIAS89E", "T-SOC"]));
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
            vec!["BT20-089".to_string(), "T-ALIAS89E".to_string()],
            "both cards with that name were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ALIAS89E".to_string()]),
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
                "BT20-089".to_string(),
                "T-SOC".to_string()
            ]),
            "the candidate the player did NOT choose stayed under the host"
        );
    }
    // A DIFFERENT card treated as 「永住瑛士」 by a (Rule) line — §2-3-1-2 makes it a second
    // candidate for the un-link, which asks about a NAME and not about this card's number.
    static ALIAS: CardDef = CardDef {
        number: "T-ALIAS89E",
        name: "Aliasmon89E",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        also_named: &["永住瑛士"],
        ..CardDef::EMPTY
    };
}
