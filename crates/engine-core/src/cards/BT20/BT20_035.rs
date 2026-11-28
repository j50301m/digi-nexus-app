//! BT20-035 Kazuchimon（カヅチモン） — Digimon / Yellow·Green (DUAL) / Lv.6 / DP 12000 / play cost 12 / Mega /
//!   Vaccine / [Shaman]/[Abadin Electronics]/[SEEKERS].
//! Digivolve: Purple Lv.5: Cost 4 / Green Lv.5: Cost 4 (the digivolve-requirement colours are
//!   PURPLE/GREEN — a cross-colour DUAL, distinct from the card's yellow·green identity; §4-24 two
//!   single-colour OR lines, NEVER `colors:&[Purple,Green]`).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Pulsemon] in text or w/[SEEKERS] trait: Cost 3.
//! [Effect]
//!   ＜Fortitude＞
//!   [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or
//!     Tamers can't unsuspend until the end of their turn.
//!   [All Turns] When Tamer cards are placed in this Digimon's digivolution cards, activate 1 of this
//!     Digimon's [When Digivolving] effects. Then, 1 of your Digimon may attack your opponent's Digimon.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When your security stack is removed from, if this Digimon has
//!     [Fenriloogamon] in its name, ＜Recovery +1 ≪Deck≫＞.
//! [Security] (none)
//! Q&A: Q4342 — "[Pulsemon] in its text" includes name/traits/effects/inherited/(Rule)/reqs/DNA/etc.
//!   Q4343 — the [When Digivolving] may suspend a DIFFERENT card from the one given "can't unsuspend".
//!   Q4344 — [Security] effects take precedence on a security check.
//!
//! - DUAL: yellow·green identity, PURPLE/GREEN Lv.5 cost-4 digivolve line → two single-colour OR lines.
//!
//! References: §16-27, §4-3-1.

use crate::card_query::catalog::bt20_035 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_035::RESTRICT_PROMPT;
use crate::decision::prompt::catalog::bt20_035::SUSPEND_PROMPT;

use crate::decision::prompt::catalog::bt20_035::ATTACKER_PICK;

/// The opponent's battle-area "Digimon or Tamer" instances (field Digimon incl. egg §4-3-1, or a
/// Tamer) — the targeting set the AND-only `Filter` can't express (BT19-050 idiom).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[When Digivolving]`: suspend 1 opponent Digimon/Tamer, then restrict 1 (independently chosen, Q4343)
/// from unsuspending until the end of their turn.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let to_suspend = ctx.pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PROMPT)?;
    let ops = to_suspend
        .into_iter()
        .map(|iid| Op::Suspend { iid })
        .collect();
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        let to_restrict =
            ctx.pick_from_iids_prompt(opponent_digimon_or_tamer(ctx), 1, 1, &RESTRICT_PROMPT)?;
        Ok(Outcome::Sequence(
            Simultaneous::Restrict {
                targets: to_restrict,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            }
            .into_ops(),
        ))
    }))
}

fn able_attackers(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Digimon))
        .collect()
}

/// `[All Turns]` `When::WhenUnderPlaced`: when a TAMER is placed in THIS Digimon's digivolution cards,
/// re-activate 1 of this Digimon's [When Digivolving] effects, then 1 of your Digimon may attack an
/// opponent's Digimon.
fn tamer_under_placed(ctx: &Ctx) -> RunResult {
    let Event::UnderPlaced { host, tamer, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // This carrier ("this Digimon's digivolution cards") AND the placed card is a TAMER.
    if host != me || !tamer {
        return Ok(Outcome::Nothing);
    }
    // "activate 1 of this Digimon's [When Digivolving] effects" (the printed top box, re-run).
    Ok(Outcome::then_sequence(
        vec![Op::ActivateEffectBox {
            target_iid: me,
            invocation: EffectInvocation {
                as_this_effect: None,

                all_boxes: false,
                under_card: None,
                optional: false,
            },
            when: When::WhenDigivolving,
            include_under: false,
            only_bottom: false,
            only_top_under: false,
        }],
        |ctx, _| {
            let mut ops = Vec::new();
            // "Then, 1 of your Digimon may attack your opponent's Digimon." (labeled gate → able-attacker pick.)
            let attackers = able_attackers(ctx);
            if !attackers.is_empty()
                && let Some(attacker) = ctx
                    .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
                    .first()
                    .cloned()
            {
                // The card-side may was accepted; target selection cannot decline again.
                ops.push(Op::ForceAttack {
                    attacker,
                    end_of_turn: false,
                    suspend: true,
                    digimon_only: true,
                });
            }
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// inherited `[All Turns][OPT]` `When::WhenSecurityRemoved`: when YOUR security stack is removed from,
/// if THE CARRIER has [Fenriloogamon] in its name, ＜Recovery +1 ≪Deck≫＞.
fn inherited_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "your security stack"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if this Digimon has [Fenriloogamon] in its name" — the live instance name (honours an override).
    if !ctx.matches_name(&me, &query::NAME_CONTAINS_1) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-035",
    name: "カヅチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // DUAL digivolve requirement = two single-colour OR lines: PURPLE/GREEN Lv.5 cost 4.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Pulsemon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            in_text: Some(TextToken::Pulsemon),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[SEEKERS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["シーカーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::ABADIN_ELECTRONICS,
        crate::TypeTrait::SEEKERS,
    ],
    properties: &[Property::Fortitude],
    effect_texts: &[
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
                "[When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, 1 of their Digimon or Tamers can't unsuspend until the end of their turn.",
                "【進化時】相手のデジモン/テイマー1体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When Tamer cards are placed in this Digimon's digivolution cards, activate 1 of this Digimon's [When Digivolving] effects. Then, 1 of your Digimon may attack your opponent's Digimon.",
                "【お互いのターン】このデジモンの進化元にテイマーカードが置かれたとき、このデジモンの【進化時】効果1つを発揮する。その後、自分のデジモン1体で相手のデジモンにアタックできる。",
                "【雙方回合】馴獸師卡放置在此數碼寶貝的進化元時，發揮此數碼寶貝1項【進化時】效果。之後，可以使用我方1隻數碼寶貝攻擊對方的數碼寶貝。",
                "【双方的回合】当此数码宝贝的进化源中放置驯兽师卡牌时，发动此数码宝贝的1个【进化时】效果。此后，可以用我方的1只数码宝贝攻击对方数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, if this Digimon has [Fenriloogamon] in its name, ＜Recovery +1 ≪Deck≫＞.",
                "【お互いのターン】[ターンに1回]自分のセキュリティが減ったとき、このデジモンが名称に「フェンリルガモン」を含むなら、≪リカバリー+1《デッキ》≫。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，若此數碼寶貝名稱包含「芬里爾狼獸」，《復活+1《卡組》》。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，若此数码宝贝的名称中包含“芬里尔魔狼兽”，则《恢复+1〈卡组〉》。",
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
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| tamer_under_placed(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GRN5: CardDef = CardDef {
        number: "T-G5",
        name: "Grn5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppD",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_TAM: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A driver whose [Main] effect places the Tamer at hand index 0 under Kazuchimon (iid 1) — an
    // effect-driven placement that fires the host's `When::WhenUnderPlaced` with `tamer = true`.
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceHandCardUnderAsDigivolution {
                            host: ctx.game.test_reference(1),
                            hand_index: 0,
                            bottom: true,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn special_lines_and_fortitude() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Pulsemon) && r.cost == 3),
            "[Pulsemon] in text Lv.5 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["シーカーズ"] && r.cost == 3)
        );
        assert!(
            CARD.properties.contains(&Property::Fortitude),
            "＜Fortitude＞ printed"
        );
    }

    // [When Digivolving]: suspend an opponent Digimon, then restrict a (possibly different) opponent
    // Tamer from unsuspending — exercising the Digimon-OR-Tamer targeting and Q4343 split.
    #[test]
    fn when_digivolving_suspends_digimon_and_restricts_tamer() {
        let reg = Registry::new(vec![&CARD, &GRN5, &OPP_D, &OPP_TAM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G5"], false)); // a green Lv.5 source
        g.players[0].hand = vec!["BT20-035".into()];
        g.players[0].deck = vec!["T-G5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPPD"], false)); // opponent Digimon
        g.players[1].battle.push(inst(11, &["T-OPPT"], false)); // opponent Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut step = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    step += 1;
                    if step == 1 {
                        e.answer_choice(Answer::Iids(vec![10])) // suspend the Digimon
                    } else {
                        e.answer_choice(Answer::Iids(vec![11])) // restrict the Tamer
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp_d = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp D");
        assert!(opp_d.suspended, "the opponent Digimon was suspended");
        let mods = crate::collect_modifiers(c, &reg, 11);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "the opponent Tamer can't unsuspend"
        );
    }

    // [All Turns]: placing a TAMER in this Digimon's dvc re-activates the [When Digivolving] (suspends an
    // opponent again). A Tamer is placed under Kazuchimon via PlaceHandCardUnderAsDigivolution. Decisions
    // are driven by KIND (the gate ordering depends on whether an able attacker exists).
    #[test]
    fn tamer_under_placed_reactivates_when_digivolving() {
        let reg = Registry::new(vec![&CARD, &TAMER, &OPP_D, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT20-035"], false)); // Kazuchimon (the host)
        g.players[0].battle.push(inst(2, &["T-PLC"], false)); // the driver
        g.players[0].hand = vec!["T-TAM".into()];
        g.players[1].battle.push(inst(10, &["T-OPPD"], false)); // an UNSUSPENDED opponent Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if e.decision().unwrap().prompt.label.as_ref() == Some(&ATTACKER_PICK) =>
                {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .expect("target")
                            .suspended
                    );
                    assert!(
                        crate::collect_modifiers(e.game(), &reg, 10)
                            .contains(&Modifier::Restrict(Restriction::Unsuspend))
                    );
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // suspend / restrict
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(
            opp.suspended,
            "the re-activated [When Digivolving] suspended the opponent's Digimon"
        );
    }

    // Inherited [All Turns][OPT]: when YOUR security is removed and the carrier has [Fenriloogamon] in
    // its name, ＜Recovery +1＞. Here the carrier is renamed via also_named is not available; we use a
    // top card literally named to contain "Fenriloogamon".
    #[test]
    fn inherited_recovery_when_fenriloogamon_name() {
        static FENRI: CardDef = CardDef {
            number: "T-FEN",
            name: "フェンリルガモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        static TRASHER: CardDef = CardDef {
            number: "T-TR",
            name: "Trashermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FENRI, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        // p0 carrier: a [Fenriloogamon] top over Kazuchimon's inherited box (iid 1 → inherited live).
        g.players[0]
            .battle
            .push(inst(1, &["BT20-035", "T-FEN"], false));
        // p0's own effect trashes p0's top security (a removal from "your security stack").
        g.players[0].battle.push(inst(2, &["T-TR"], false));
        g.players[0].security = vec!["T-FEN".into(), "T-FEN".into()];
        g.players[0].deck = vec!["T-FEN".into()]; // the Recovery card
        let mut e = Engine::new(g, &reg);
        let sec_before = e.committed().players[0].security.len();
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // One card was trashed by the effect (-1), then ＜Recovery +1＞ added one back from the deck:
        // net the same count as before (2 → 1 → 2).
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "＜Recovery +1＞ offset the security removal"
        );
    }
    #[test]
    fn accepted_attack_is_digimon_only_after_invoked_effect() {
        let reg = Registry::new(vec![&CARD, &TAMER, &OPP_D, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["BT20-035"], false));
        g.players[0].battle.push(inst(2, &["T-PLC"], true));
        g.players[0].hand.push("T-TAM".into());
        g.players[1].battle.push(inst(10, &["T-OPPD"], false));
        g.players[1].security = vec!["T-TAM".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut gates = 0;
        let mut accepted = false;
        for _ in 0..30 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, min, .. }
                    if d.prompt.label.as_ref() == Some(&ATTACKER_PICK) =>
                {
                    assert_eq!(d.prompt.label.as_ref(), Some(ATTACKER_PICK.text()));
                    gates += 1;
                    accepted = true;
                    assert!(e.game().players[1].battle[0].suspended);
                    assert!(
                        crate::collect_modifiers(e.game(), &reg, 10)
                            .contains(&Modifier::Restrict(Restriction::Unsuspend))
                    );
                    assert_eq!(min, 0);
                    assert_eq!(options, vec![1]);
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    assert_eq!(min, 1);
                    if d.prompt.label.as_ref() == Some(&ATTACKER_PICK) {
                        assert_eq!(options, vec![1]);
                        e.answer_choice(Answer::Iids(vec![1]))
                    } else {
                        assert_eq!(options, vec![10]);
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                }
                DecisionKind::ChooseMode { .. } if !accepted => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision after accepting attack: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(gates, 1);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended)
        );
        assert!(c.players[1].battle.is_empty());
        assert_eq!(c.players[1].security.len(), 2);
        assert!(c.players[1].trash.iter().any(|c| c == "T-OPPD"));
    }
}
