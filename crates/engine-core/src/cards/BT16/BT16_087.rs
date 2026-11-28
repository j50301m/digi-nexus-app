//! BT16-087 Kosuke Kisakata（象潟講介） — Tamer / Black / play 4 / [SoC]. ＜Mind Link＞ (§16-28).
//! [Effect] [Security] Play this card without paying the cost.
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Main] ＜Mind Link＞ with 1 of your Digimon with the [X Antibody] or [SoC] trait. (Place this
//!     Tamer as that Digimon's bottom digivolution card if there are no Tamer cards in its
//!     digivolution cards.)
//! [Inherited] [All Turns] While this Digimon has the [X Antibody] or [SoC] trait, it gains ＜Piercing＞
//!     and ＜Blocker＞.
//!   [End of All Turns] You may play 1 [Kosuke Kisakata] from this Digimon's digivolution cards
//!     without paying the cost.
//! [Security] (the [Security] above)
//! Q&A: Q2680 — the [End of All Turns] un-link plays THIS card itself from under the host.

use crate::card_query::catalog::bt16_087 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_087::LINK_PICK;
use crate::decision::prompt::catalog::bt16_087::UNLINK_GATE;
use crate::decision::prompt::catalog::bt16_087::UNLINK_PICK;

/// The ＜Mind Link＞ host predicate: the carrier's top has the [X-Antibody] or [SoC] TRAIT.
fn host_matches<'g, B: ScopedBoardRead<'g>>(
    game: B,
    registry: impl RegistryRead<'g>,
    iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> bool {
    let registry = registry.read_registry();

    top_card_def(game, registry, iid).is_some_and(|d| {
        crate::card_query::catalog::bt16_087::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt16_087::TRAIT_EXACT_2.matches(&d)
    })
}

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
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            host_matches(ctx.game, ctx.registry, iid)
                && !crate::host_has_tamer_under(ctx.game, ctx.registry, iid)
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

/// Inherited `[All Turns]`: while the carrier has the [X-Antibody]/[SoC] trait, grant ＜Piercing＞+＜Blocker＞.
fn inherited_grant_condition(pctx: &PersistentCtx) -> bool {
    pctx.self_iid
        .clone()
        .as_ref()
        .is_some_and(|iid| host_matches(pctx.game, pctx.registry, iid))
}

/// §2-3-1-2: the face names 「象潟講介」, so a card TREATED AS that name by a (Rule) line
/// qualifies too — the referrer is this card.
fn is_kosuke_kisakata(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

fn unlink(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !any_under_card(ctx, host.clone(), is_kosuke_kisakata) {
        return Ok(Outcome::Nothing); // no such Tamer among this host's digivolution cards
    }
    ctx.activate_selection(&UNLINK_GATE, |ctx| {
        let Some(card) = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_cards_where_prompt(&host, is_kosuke_kisakata, 1, 1, &UNLINK_PICK)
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
    number: "BT16-087",
    name: "象潟講介",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::SOC],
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
                "[Main] ＜Mind Link＞ with 1 of your Digimon with the [X Antibody] or [SoC] trait. (Place this Tamer as that Digimon's bottom digivolution card if there are no Tamer cards in its digivolution cards.)",
                "【メイン】特徴に「X抗体」/「SoC」を持つ自分のデジモン1体に≪マインドリンク≫（このテイマーを、進化元にテイマーカードが無いそのデジモンの進化元の下に置く）。",
                "【主要】與我方1隻擁有「X抗體」/「SoC」特徵的數碼寶貝《意識連結》（將此馴獸師放置在進化元中沒有馴獸師卡的數碼寶貝的進化元下面）。",
                "【主要】与我方1只拥有“X抗体”/“SoC”特征的数码宝贝《意识链接》（将此驯兽师置于该进化源中没有驯兽师卡牌的数码宝贝的进化源最下方）。",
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
                "[End of All Turns] You may play 1 [Kosuke Kisakata] from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン終了時】このデジモンの進化元から、「象潟講介」1枚をコストを支払わずに登場できる。",
                "【雙方回合結束時】從此數碼寶貝的進化元中，1張「象潟講介」不需耗費消耗值即可登場。",
                "【双方的回合结束时】可以从此数码宝贝的进化源中，不支付费用登场1张“象泻讲介”。",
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
                Modifier::Keyword(Property::Piercing),
                Modifier::Keyword(Property::Blocker),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [X-Antibody]-trait Digimon host.
    static XANTI: CardDef = CardDef {
        number: "T-XA",
        name: "Doruguremon (X抗体)",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::X_ANTIBODY, crate::TypeTrait::SOC], // both traits present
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

    // [Main] ＜Mind Link＞: place the Tamer under an [X-Antibody]/[SoC] host → host gains ＜Piercing＞+＜Blocker＞.
    #[test]
    fn mind_link_places_under_xanti_host_and_grants_keywords() {
        let reg = Registry::new(vec![&CARD, &XANTI]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-XA"])); // host
        g.players[0].battle.push(inst(2, &["BT16-087"])); // the ＜Mind Link＞ Tamer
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
            vec!["BT16-087".to_string(), "T-XA".to_string()],
            "the Tamer is the host's bottom digivolution card"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "host gained ＜Piercing＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "host gained ＜Blocker＞"
        );
    }

    // A non-[X-Antibody]/[SoC] Digimon is not a legal ＜Mind Link＞ host.
    #[test]
    fn mind_link_refuses_non_matching_host() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-PLAIN"]));
        g.players[0].battle.push(inst(2, &["BT16-087"]));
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

    // [End of All Turns]: the un-link plays this Tamer back from under the host (Q2680).
    #[test]
    fn end_of_turn_unlinks_tamer_back() {
        let reg = Registry::new(vec![&CARD, &XANTI]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT16-087", "T-XA"])); // pre-linked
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
            vec!["T-XA".to_string()],
            "the host's under-Tamer was removed"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["BT16-087".to_string()])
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
        g.players[0].battle.push(inst(1, &["T-OPP2"]));
        g.players[1].security = vec!["BT16-087".into()];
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
                .any(|i| i.stack() == vec!["BT16-087".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
    }

    // box1 [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT16-087"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3 from ≤2");
    }

    // box4 [Inherited][End of Opponent's Turn]: the un-link plays this Tamer back when the OPPONENT's
    // turn ends (the second registration of `unlink`).
    #[test]
    fn end_of_opponent_turn_unlinks_tamer_back() {
        let reg = Registry::new(vec![&CARD, &XANTI]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn, about to end
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT16-087", "T-XA"])); // pre-linked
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
            vec!["T-XA".to_string()],
            "the host's under-Tamer was removed"
        );
        assert_eq!(
            c.players[0].battle.len(),
            battle_before + 1,
            "battle count +1"
        );
    }
    // A DIFFERENT card treated as 「象潟講介」 by a (Rule) line — §2-3-1-2 makes it a second
    // candidate for the un-link, which asks about a NAME and not about this card's number.
    static ALIAS: CardDef = CardDef {
        number: "T-ALIAS87K",
        name: "Aliasmon87K",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        also_named: &["象潟講介"],
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO cards named 「象潟講介」 among the host's digivolution
    // cards the un-link's card is a CHOSEN one. Slot 0 holds a non-qualifying card, so the
    // second candidate is the THIRD slot — an answer read as a slot index takes the wrong card.
    #[test]
    fn the_player_chooses_which_named_tamer_the_unlink_plays() {
        let reg = Registry::new(vec![&CARD, &XANTI, &PLAIN, &ALIAS]);
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["T-PLAIN", "BT16-087", "T-ALIAS87K", "T-XA"]));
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
            vec!["BT16-087".to_string(), "T-ALIAS87K".to_string()],
            "both cards with that name were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ALIAS87K".to_string()]),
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
                "BT16-087".to_string(),
                "T-XA".to_string()
            ]),
            "the candidate the player did NOT choose stayed under the host"
        );
    }
}
