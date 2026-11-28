//! BT17-091 Code Cracker Fang（クラッカー・ファング） — Tamer / Purple / play 4 / [SoC]. ＜Mind Link＞ (§16-28).
//! [Effect] [Security] Play this card without paying the cost.
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Main] ＜Mind Link＞ with 1 of your Digimon with the [Dark Animal] or [SoC] trait. (Place this
//!     Tamer as that Digimon's bottom digivolution card if there are no Tamer cards in its
//!     digivolution cards.)
//!   (Rule) Name: Also treated as [Eiji Nagasumi].
//! [Inherited] [All Turns] While this Digimon has the [Dark Animal] or [SoC] trait, it gains
//!   ＜Alliance＞ and ＜Blocker＞.
//!   [End of All Turns] You may play 1 [Eiji Nagasumi] from this Digimon's digivolution cards
//!     without paying the cost.
//! [Security] (the [Security] above)
//!
//! Q&A references: Q2874.

use crate::card_query::catalog::bt17_091 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_091::LINK_PICK;
use crate::decision::prompt::catalog::bt17_091::UNLINK_GATE;
use crate::decision::prompt::catalog::bt17_091::UNLINK_PICK;

/// The [Dark Animal]/[SoC] TRAIT predicate (these are `digi_types`, never attributes).
fn has_target_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt17_091::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt17_091::TRAIT_EXACT_2.matches(&d)
}

/// The ＜Mind Link＞ host predicate: a FIELD instance whose CURRENT top carries [Dark Animal]/[SoC].
fn host_matches<'g, B: ScopedBoardRead<'g>>(
    game: B,
    registry: impl RegistryRead<'g>,
    iid: impl std::borrow::Borrow<<B::Identities as IdentityFamily>::Instance>,
) -> bool {
    let registry = registry.read_registry();

    top_card_def(game, registry, iid).is_some_and(|d| has_target_trait(&d))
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

/// Inherited `[All Turns]`: WHILE the carrier (host) carries [Dark Animal]/[SoC], grant
/// ＜Alliance＞ + ＜Blocker＞.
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

/// Inherited `[End of All Turns]` un-link: gate yes/no, then the player picks the named Tamer
/// among the host's digivolution cards and it is played back as a Tamer (free). `ctx.self_iid`
/// is the HOST (the carrier instance).
fn unlink(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !any_under_card(ctx, host.clone(), is_eiji_nagasumi) {
        return Ok(Outcome::Nothing); // no such Tamer among this host's digivolution cards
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
    number: "BT17-091",
    name: "クラッカー・ファング",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::SOC],
    also_named: &["永住瑛士"],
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
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Mind Link＞ with 1 of your Digimon with the [Dark Animal] or [SoC] trait. (Place this Tamer as that Digimon's bottom digivolution card if there are no Tamer cards in its digivolution cards.)",
                "【メイン】特徴に「魔獣型」/「SoC」を持つ自分のデジモン1体に≪マインドリンク≫（このテイマーを、進化元にテイマーカードが無いそのデジモンの進化元の下に置く）。",
                "【主要】與我方1隻擁有「魔獸型」/「SoC」特徵的數碼寶貝《意識連結》（將此馴獸師放置在進化元中沒有馴獸師卡的數碼寶貝的進化元下面）。",
                "【主要】与我方1只拥有“魔兽型”/“SoC”特征的数码宝贝《意识链接》（将此驯兽师置于该进化源中没有驯兽师卡牌的数码宝贝的进化源最下方）。",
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
                Modifier::Keyword(Property::Alliance),
                Modifier::Keyword(Property::Blocker),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dark Animal]-trait Digimon host (matches the predicate).
    static DARKANIMAL: CardDef = CardDef {
        number: "T-DA",
        name: "Darkanimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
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

    #[test]
    fn also_named_eiji() {
        assert!(crate::test_name_is(&CARD, "永住瑛士"));
        assert!(crate::test_name_is(&CARD, "クラッカー・ファング"));
    }

    // [Main] ＜Mind Link＞: place under a [Dark Animal] host → it gains ＜Alliance＞+＜Blocker＞.
    #[test]
    fn mind_link_places_under_dark_animal_and_grants_keywords() {
        let reg = Registry::new(vec![&CARD, &DARKANIMAL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-DA"]));
        g.players[0].battle.push(inst(2, &["BT17-091"]));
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
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack(),
            vec!["BT17-091".to_string(), "T-DA".to_string()],
            "the Tamer is the host's bottom digivolution card"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Alliance),
            "host gained ＜Alliance＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "host gained ＜Blocker＞"
        );
    }

    // A non-matching Digimon is not a legal ＜Mind Link＞ host.
    #[test]
    fn mind_link_refuses_non_matching_host() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-PLAIN"]));
        g.players[0].battle.push(inst(2, &["BT17-091"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Tamer stayed (no legal host)"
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
        g.players[0].battle.push(inst(1, &["BT17-091"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3 from ≤2");
    }

    // [End of All Turns]: the un-link plays this Tamer back from under the host (Q2874).
    #[test]
    fn end_of_turn_unlinks_tamer_back() {
        let reg = Registry::new(vec![&CARD, &DARKANIMAL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-091", "T-DA"])); // pre-linked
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
            vec!["T-DA".to_string()],
            "the host's under-Tamer was removed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT17-091".to_string()]),
            "the un-linked Tamer re-entered as a Tamer instance"
        );
        assert_eq!(
            c.players[0].battle.len(),
            battle_before + 1,
            "battle count +1"
        );
    }

    // box4 [End of Opponent's Turn] (same handler as box3 via the opponent-turn `When`).
    #[test]
    fn end_of_opponent_turn_unlinks_tamer_back() {
        let reg = Registry::new(vec![&CARD, &DARKANIMAL]);
        let mut g = game();
        g.turn = 1; // the opponent's turn is ending
        g.players[0].battle.push(inst(1, &["BT17-091", "T-DA"])); // pre-linked, owned by p0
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
            vec!["T-DA".to_string()],
            "the host's under-Tamer was removed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT17-091".to_string()]),
            "the un-linked Tamer re-entered"
        );
        assert_eq!(
            c.players[0].battle.len(),
            battle_before + 1,
            "battle count +1"
        );
    }

    // box0 [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT17-091".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-091")),
            "Code Cracker Fang was played from security for free"
        );
    }

    // §15-10 / §15-11-1: with TWO cards named 「永住瑛士」 among the host's digivolution
    // cards the un-link's card is a CHOSEN one. Slot 0 holds a non-qualifying card, so the
    // second candidate is the THIRD slot — an answer read as a slot index takes the wrong card.
    #[test]
    fn the_player_chooses_which_named_tamer_the_unlink_plays() {
        let reg = Registry::new(vec![&CARD, &DARKANIMAL, &PLAIN, &ALIAS]);
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["T-PLAIN", "BT17-091", "T-ALIAS91E", "T-DA"]));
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
            vec!["BT17-091".to_string(), "T-ALIAS91E".to_string()],
            "both cards with that name were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ALIAS91E".to_string()]),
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
                "BT17-091".to_string(),
                "T-DA".to_string()
            ]),
            "the candidate the player did NOT choose stayed under the host"
        );
    }
    // A DIFFERENT card treated as 「永住瑛士」 by a (Rule) line — §2-3-1-2 makes it a second
    // candidate for the un-link, which asks about a NAME and not about this card's number.
    static ALIAS: CardDef = CardDef {
        number: "T-ALIAS91E",
        name: "Aliasmon91E",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        also_named: &["永住瑛士"],
        ..CardDef::EMPTY
    };

    // BT14-087 IS 「永住瑛士」 by its printed name and this card is 「永住瑛士」 by its (Rule)
    // line, so with both under one host the un-link's question offers BOTH — asking about the
    // card's NUMBER offered only itself.
    #[test]
    fn a_rule_alias_sibling_under_the_same_host_is_a_candidate() {
        let reg = Registry::new(vec![
            &CARD,
            &DARKANIMAL,
            &PLAIN,
            &crate::cards::card_bt14_087::CARD,
        ]);
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["T-PLAIN", "BT17-091", "BT14-087", "T-DA"]));
        let mut e = Engine::new(g, &reg);
        let mut first: Vec<CardId> = Vec::new();
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. } => {
                    if first.is_empty() {
                        first = options.clone();
                    }
                    let last = options.len().saturating_sub(1);
                    e.answer_choice(Answer::Indices(vec![last]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            first,
            vec!["BT17-091".to_string(), "BT14-087".to_string()],
            "both 「永住瑛士」 under the host were offered — this card by its (Rule) line, \
             BT14-087 by its printed name"
        );
    }
}
