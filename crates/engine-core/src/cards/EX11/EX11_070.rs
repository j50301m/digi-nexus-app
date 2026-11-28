//! EX11-070 Unchained（アンチェイン） — Tamer / White / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [End of Your Turn] 2 of your Digimon may DNA digivolve into [ExMaquinamon] in the hand. Then, this
//!     Tamer may ＜Mind Link＞ with 1 of your Digimon with [Maquinamon] in its text.
//! [Inherited Effect]
//!   [All Turns] This Digimon with [Maquinamon] in its text can't have less than 1000 DP, and your
//!     opponent's effects can't trash its stacked cards.
//!   [End of All Turns] You may play 1 [Unchained] from this Digimon's digivolution cards without paying
//!     the cost.
//! [Security] (the [Security] above)
//! Q&A:
//!   Q5940 — the [End of Your Turn] box may be used to ＜Mind Link＞ WITHOUT DNA digivolving (both halves
//!     are independent "may"s).
//!   Q5941 — "can't have less than 1000 DP" is a §-floor applied AFTER all DP changes are summed onto the
//!     original DP (5000 +2000 −7000 → clamps to 1000).
//!   Q5942 — "[X] in its text" spans name / traits / effects / inherited / (Rule) / digivolve / DNA /
//!     DigiXros / burst / App-Fusion / Link / Assembly.
//!   Q5943 — "can't trash stacked cards" protects BOTH the cards stacked on top AND the bottom (dv) cards
//!     from the opponent's effects.
//!
//! Q&A references: Q2459.

use crate::card_query::catalog::ex11_070 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_070::UNLINK_PICK;

use crate::decision::prompt::catalog::ex11_070::UNLINK_GATE;

use crate::decision::prompt::catalog::ex11_070::LINK_PICK;

use crate::decision::prompt::catalog::ex11_070::DNA_SET_PROMPT;

fn maquinamon_in_text(d: &impl CardFacts) -> bool {
    crate::card_query::catalog::ex11_070::TEXT_MAQUINAMON.matches(d)
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Turn]
    }
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// The second printed "may" reads its hosts after any preceding DNA result.
fn mind_link_after_dna(ctx: &Ctx, me: Iid) -> RunResult {
    if is_suspended(ctx.game, &me) {
        return Ok(Outcome::Nothing);
    }
    let link_cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| maquinamon_in_text(&d))
                && !crate::host_has_tamer_under(ctx.game, ctx.registry, iid)
        })
        .collect();
    if link_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(host) = ctx
        .pick_from_iids_prompt(link_cands, 0, 1, &LINK_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MindLink { tamer: me, host }]))
}

/// `[End of Your Turn]`: (a) 2 of your Digimon MAY DNA digivolve into [ExMaquinamon] in hand, THEN
/// (b) this Tamer MAY ＜Mind Link＞ with 1 of your Digimon with [Maquinamon] in its text (Q5940 — both
/// halves independent).
fn end_of_your_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of YOUR Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // (a) DNA digivolve into [ExMaquinamon] in hand, using 2 of your Digimon.
    {
        let hand_cands: Vec<(usize, CardId)> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon
                        && !d.dna().is_empty()
                        && query::NAME_EXACT_1.matches(&d)
                })
            })
            .map(|(i, c)| (i, c.clone()))
            .collect();
        let sources: Vec<Iid> = ctx.all_digimons(Filter::your_digimon());
        if !hand_cands.is_empty()
            && sources.len() >= 2
            && let Some((hand_idx, picked)) = ctx.pick_dna_field_set_prompt(
                DnaTargetSlot {
                    zone: CardZone::Hand,
                    candidates: hand_cands,
                },
                DnaSourceSlots::optional_pool(sources),
                None,
                &DNA_SET_PROMPT,
            )?
        {
            return Ok(Outcome::then_sequence(
                vec![Op::DnaDigivolve {
                    hand_idx,
                    sources: picked,
                    then: None,
                }],
                move |ctx, _applied| mind_link_after_dna(ctx, me),
            ));
        }
    }
    mind_link_after_dna(ctx, me)
}

fn inherited_grant_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| maquinamon_in_text(&d))
}

/// §2-3-1-2: the face names 「アンチェイン」, so a card TREATED AS that name by a (Rule) line
/// qualifies too — the referrer is this card.
fn is_unchained(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_2.matches(&d)
}

/// Inherited `[End of All Turns]` un-link: gate yes/no, then the player picks the named Tamer
/// among the host's digivolution cards and it is played back as a Tamer (free). `ctx.self_iid`
/// is the HOST (the carrier instance).
fn end_of_all_turns_unplay(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !any_under_card(ctx, host.clone(), is_unchained) {
        return Ok(Outcome::Nothing); // no such Tamer among this host's digivolution cards
    }
    ctx.activate_selection(&UNLINK_GATE, |ctx| {
        let Some(card) = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_cards_where_prompt(&host, is_unchained, 1, 1, &UNLINK_PICK)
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
    number: "EX11-070",
    name: "アンチェイン",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] 2 of your Digimon may DNA digivolve into [ExMaquinamon] in the hand. Then, this Tamer may ＜Mind Link＞ with 1 of your Digimon with [Maquinamon] in its text.",
                "【自分のターン終了時】自分のデジモン2体で手札の「エクスマキナモン」にジョグレス進化できる。その後、このテイマーを「マキナモン」の記述がある自分のデジモン1体に≪マインドリンク≫できる。",
                "【我方回合結束時】可將我方2隻數碼寶貝合體進化成手牌中的「EX瑪奇納獸」。之後，此馴獸師可以與我方1隻有記載「瑪奇納獸」的數碼寶貝《意識連結》。",
                "【我方的回合结束时】可以将我方2只数码宝贝合步进化成手牌中的“EX玛机那兽”。此后，可以将此驯兽师与我方1只记述有“玛机那兽”的数码宝贝《意识链接》。",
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
                "[End of All Turns] You may play 1 [Unchained] from this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン終了時】このデジモンの進化元から、「アンチェイン」1枚をコストを支払わずに登場できる。",
                "【雙方回合結束時】從此數碼寶貝的進化元中，1張「安琴恩」不需耗費消耗值即可登場。",
                "【双方的回合结束时】可以从此数码宝贝的进化源中，不支付费用登场1张“安琴恩”。",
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
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_your_turn(ctx),
            },
        ),
        // [End of All Turns] inherited un-play = the two-effect idiom (both inherited).
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_all_turns_unplay(ctx),
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_all_turns_unplay(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always, // [All Turns]
        apply: PersistentApply::Conditional {
            condition: inherited_grant_condition,
            grants: &[
                Modifier::MinDp(1000),
                Modifier::Immune(Immunity::DigivolutionTrashByEffects),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Maquinamon]-in-text host (use EX11-027 Maquinamon's number — caught by name-contains).
    static MAQUINAMON: CardDef = CardDef {
        number: "EX11-027",
        name: "マキナモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A non-[Maquinamon] host.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn tamer_with_inherited_persistent() {
        assert_eq!(CARD.card_type, CardType::Tamer);
        assert_eq!(CARD.colors, &[Color::White]);
        assert_eq!(CARD.persistent.len(), 1, "the inherited [All Turns] box");
        assert_eq!(CARD.persistent[0].active_at, ActiveAt::Inherited);
    }

    // [Start of Your Turn]: memory ≤ 2 sets it to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-070"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // Inherited [All Turns]: while buried under a [Maquinamon] host, that host gains
    // `Immunity::DigivolutionTrashByEffects` — an opponent effect can't trash its stacked cards.
    #[test]
    fn inherited_grants_stack_trash_immunity_under_maquinamon() {
        // A p1 [Main] Option that tries to trash iid 1's bottom digivolution card.
        static OPP_TRASH: CardDef = CardDef {
            number: "T-OTR",
            name: "OppTrasher",
            card_type: CardType::Option,
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashBottomDigivolution {
                            iid: ctx.game.test_reference(1),
                            count: Declared::Fixed(1),
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MAQUINAMON, &OPP_TRASH]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn: their effect tries the trash
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3; // p1's turn: memory on p1's own (negative) side so the turn does not immediately end
        g.next_iid = 30;
        // Unchained buried as the bottom digivolution card under a [Maquinamon] host (p0's).
        g.players[0]
            .battle
            .push(inst(1, &["EX11-070", "EX11-027"], false));
        g.players[1].hand = vec!["T-OTR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host survives");
        assert!(
            host.stack().contains(&"EX11-070".to_string()),
            "the opponent's effect could NOT trash the stacked Unchained (Q5943 immunity)"
        );
    }

    // Inherited [All Turns] DP-floor (Q5941): a [Maquinamon]-in-text host with Unchained buried
    // under it can't read below 1000 effective DP even after a big reduction; a non-[Maquinamon] host
    // (no buried Unchained matching, or a non-matching top) gets no floor.
    #[test]
    fn inherited_floors_maquinamon_host_at_1000_dp() {
        let reg = Registry::new(vec![&CARD, &MAQUINAMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // Unchained buried under a [Maquinamon] host (base 6000 DP), reduced by -8000 (would floor to
        // 0 without the MinDp clamp).
        let mut maq = inst(1, &["EX11-070", "EX11-027"], false);
        maq.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-8000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(maq);
        // A non-[Maquinamon] host (base 4000 DP) with Unchained buried + the same reduction — no floor.
        let mut plain = inst(2, &["EX11-070", "T-PLAIN"], false);
        plain.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-8000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(plain);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            1000,
            "the [Maquinamon] host is clamped up to the 1000 DP floor (Q5941)"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            0,
            "a non-[Maquinamon] host has no floor → reduced to 0"
        );
    }

    // Inherited immunity does NOT apply under a NON-[Maquinamon] host (gate off).
    #[test]
    fn inherited_no_immunity_under_non_maquinamon() {
        static OPP_TRASH: CardDef = CardDef {
            number: "T-OTR",
            name: "OppTrasher",
            card_type: CardType::Option,
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashBottomDigivolution {
                            iid: ctx.game.test_reference(1),
                            count: Declared::Fixed(1),
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN, &OPP_TRASH]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3; // p1's turn: memory on p1's own (negative) side so the turn does not immediately end
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-070", "T-PLAIN"], false)); // non-[Maquinamon] host
        g.players[1].hand = vec!["T-OTR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let host = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host survives");
        assert!(
            !host.stack().contains(&"EX11-070".to_string()),
            "no immunity under a non-[Maquinamon] host → the stacked Unchained was trashed"
        );
    }

    // [End of Your Turn] (effect index 2), the ＜Mind Link＞ half: with no [ExMaquinamon] in hand the
    // DNA half never asks, so ending your turn only offers the link.
    #[test]
    fn end_of_your_turn_mind_links_with_maquinamon() {
        let reg = Registry::new(vec![&CARD, &MAQUINAMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-070"], false)); // Unchained, the Tamer
        g.players[0].battle.push(inst(2, &["EX11-027"], false)); // the [Maquinamon] host
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[
                Answer::Bool(true),    // the ＜Mind Link＞ gate
                Answer::Iids(vec![2]), // the [Maquinamon] host
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack()),
            Some(vec!["EX11-070".to_string(), "EX11-027".to_string()]),
            "the Tamer went UNDER the [Maquinamon] host (＜Mind Link＞)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "…so its own Tamer instance left the field"
        );
    }

    // Inherited [End of All Turns] (effect index 3, YOUR turn): the buried Unchained plays itself
    // back out as a Tamer for free.
    #[test]
    fn inherited_end_of_your_turn_replays_the_tamer() {
        let reg = Registry::new(vec![&CARD, &MAQUINAMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-070", "EX11-027"], false)); // Unchained buried under the host
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["EX11-027".to_string()]),
            "the Unchained left the host's digivolution cards"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().is_some_and(|t| t == "EX11-070")),
            "…and is a Tamer on the field again"
        );
        assert_eq!(
            c.memory, -3,
            "the replay was free — only the Pass moved memory"
        );
    }

    // Inherited [End of All Turns] (effect index 4, the OPPONENT's turn): the same replay, fired
    // when the opponent hands the turn over.
    #[test]
    fn inherited_end_of_opponent_turn_replays_the_tamer() {
        let reg = Registry::new(vec![&CARD, &MAQUINAMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — it is theirs to end
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-070", "EX11-027"], false));
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g.players[1].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["EX11-027".to_string()]),
            "the Unchained left the host's digivolution cards"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().is_some_and(|t| t == "EX11-070")),
            "…and is a Tamer on the field again"
        );
        assert_eq!(c.turn, 0, "the turn really did change hands");
    }

    // [Security]: a checked Unchained enters the field for free as a Tamer.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"], false));
        g.players[0].security = vec![SecCard::down("EX11-070".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["EX11-070".to_string()]),
            "Unchained entered the field as a Tamer from security"
        );
    }
    // A DIFFERENT card treated as 「アンチェイン」 by a (Rule) line — §2-3-1-2 makes it a second
    // candidate for the un-link, which asks about a NAME and not about this card's number.
    static ALIAS: CardDef = CardDef {
        number: "T-ALIASUC",
        name: "AliasmonSUC",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(4),
        also_named: &["アンチェイン"],
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO cards named 「アンチェイン」 among the host's digivolution
    // cards the un-link's card is a CHOSEN one. Slot 0 holds a non-qualifying card, so the
    // second candidate is the THIRD slot — an answer read as a slot index takes the wrong card.
    #[test]
    fn the_player_chooses_which_named_tamer_the_unlink_plays() {
        let reg = Registry::new(vec![&CARD, &MAQUINAMON, &PLAIN, &ALIAS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(
            1,
            &["T-PLAIN", "EX11-070", "T-ALIASUC", "EX11-027"],
            false,
        ));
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
            vec!["EX11-070".to_string(), "T-ALIASUC".to_string()],
            "both cards with that name were offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-ALIASUC".to_string()]),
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
                "EX11-070".to_string(),
                "EX11-027".to_string()
            ]),
            "the candidate the player did NOT choose stayed under the host"
        );
    }
}
