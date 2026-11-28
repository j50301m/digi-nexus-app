//! BT17-040 Kazuchimon（カヅチモン） — Digimon / Yellow·Green / Lv.6 / DP 12000 / play 12 / digivolve Yellow·Green
//!   4 from Lv.5 / Mega / Vaccine / [Shaman]/[Abadin Electronics].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Pulsemon] in text: Cost 3
//!         [When Digivolving] Suspend 1 of your opponent's Digimon. If [Leon Alexander] is in this
//!           Digimon's digivolution cards, all of your opponent's Digimon gain ＜Security A. -1＞ until
//!           the end of their turn.
//!         [End of Your Turn] [Once Per Turn] If you have 3 or more security cards, 1 of your
//!           opponent's Digimon gets -6000 DP for the turn. If you have 3 or fewer, ＜Recovery +1
//!           (Deck)＞. Then, 1 of your Digimon may attack an opponent's Digimon.
//! Inherited: [All Turns] [Once Per Turn] When a card is removed from your security stack, if this
//!           Digimon has [Fenriloogamon] in its name, 1 of your opponent's Digimon gets -8000 DP for
//!           the turn.
//! Security: (none)
//! Q&A:
//!   Q2792 — the [When Digivolving] ＜Security A. -1＞ grant applies to "all of your opponent's
//!     Digimon", so it ALSO applies to opponent Digimon newly played until the end of their turn.
//!   Q2793 — with EXACTLY 3 security, BOTH the [End of Your Turn] branches fire (≥3 AND ≤3).
//!   Q2794 — the "Then, 1 of your Digimon may attack" runs regardless of the security count after the
//!     branch resolves (once the [End of Your Turn] effect activates, the "then" part always runs).

use crate::card_query::catalog::bt17_040 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_040::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt17_040::DEBUFF_6000;
use crate::decision::prompt::catalog::bt17_040::DEBUFF_8000;
use crate::decision::prompt::catalog::bt17_040::SUSPEND_OPP;

/// "[Leon Alexander] is in this Digimon's digivolution cards" — a stack read (strictly below the top).
fn leon_in_digivolution_cards(ctx: &Ctx, me: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&me) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| query::NAME_EXACT_1.matches(&d))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Suspend 1 of your opponent's Digimon."
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_OPP)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    if ops.is_empty() {
        grant_security_aura(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            grant_security_aura(ctx)
        }))
    }
}

fn grant_security_aura(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(me) = ctx.self_iid.clone()
        && leon_in_digivolution_cards(ctx, me)
    {
        // Q2792 includes later entrants; ownership stays with the activating player.
        ops.push(Op::AddTimedAura {
            suspended: None,
            recipient: None,
            controller: ctx.controller,
            dp: 0,
            keyword: Some(Kw::SecurityAttack(-1)),
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            // fired on the controller's turn → survives into the opponent's turn, expiring at its end.
            effect: None,
            side: AuraSide::Opponent,
            duration: until_their_turn_end(ctx),
            immunity: None,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn end_of_your_turn(ctx: &Ctx) -> RunResult {
    let sec = ctx.game.security_len(ctx.controller);
    let mut ops: Vec<Op> = Vec::new();
    // ≥3 security → 1 opponent Digimon -6000 DP for the turn.
    if sec >= 3
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_6000)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -6000,
            duration: Duration::ThisTurn,
        });
    }
    // ≤3 security → ＜Recovery +1 (Deck)＞ (place the top deck card face-down on top of security).
    if sec <= 3 {
        ops.push(Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        });
    }
    if ops.is_empty() {
        attack_opponent_digimon(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            attack_opponent_digimon(ctx)
        }))
    }
}

fn attack_opponent_digimon(ctx: &Ctx) -> RunResult {
    let attackers = ctx
        .game
        .battle(ctx.controller)
        .map(|inst| inst.iid())
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Digimon))
        .collect::<Vec<_>>();
    if attackers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker,
        scope: OptionalAttackScope::Digimon,
        end_of_turn: true,
    }]))
}

/// inherited `[All Turns][OPT]` `When::WhenSecurityRemoved`: when a card is removed from YOUR security
/// stack, if THE CARRIER has [Fenriloogamon] in its name, 1 opp Digimon -8000 DP for the turn.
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
    // "if this Digimon has [Fenriloogamon] in its name" — the live instance name (honours a name
    // override), so the §15-8-4 condition reads the carrier's effective name.
    if !ctx.matches_name(&me, &query::NAME_CONTAINS_2) {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_8000)? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -8000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT17-040",
    name: "カヅチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Printed Yellow·Green Lv.5 cost 4 = a §8-1-2-1 colour OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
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
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::ABADIN_ELECTRONICS,
    ],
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
                "[When Digivolving] Suspend 1 of your opponent's Digimon. If [Leon Alexander] is in this Digimon's digivolution cards, all of your opponent's Digimon gain ＜Security A. -1＞ until the end of their turn.",
                "【進化時】相手のデジモン1体をレストさせる。このデジモンの進化元に「レオン アレクサンダー」があるなら、相手のターン終了まで、相手のデジモン全てに≪Sアタック-1≫を与える。",
                "【進化時】使對方1隻數碼寶貝休息。若此數碼寶貝的進化元中有「列昂・亞歷山大」，在對方回合結束前，造成對方全數數碼寶貝《S攻擊-1》。",
                "【进化时】将对方的1只数码宝贝转换为休息状态。若此数码宝贝的进化源中存在“列昂·亚历山大”，则直到对方的回合结束为止，给与对方的所有数码宝贝《安防攻击-1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] If you have 3 or more security cards, 1 of your opponent's Digimon gets -6000 DP for the turn. If you have 3 or fewer, ＜Recovery +1 (Deck)＞. Then, 1 of your Digimon may attack an opponent's Digimon.",
                "【自分のターン終了時】[ターンに1回]自分のセキュリティが3枚以上なら、ターン終了まで、相手のデジモン1体をDP-6000。自分のセキュリティが3枚以下なら、≪リカバリー+1《デッキ》≫。その後、自分のデジモン1体で相手のデジモンにアタックできる。",
                "【我方回合結束時】［每回合1次］若我方安全區卡片有3張以上，在回合結束前，對方1隻數碼寶貝的DP值-6000。若我方安全區卡片在3張以下，《復活+1《卡組》》。之後，可使用我方1隻數碼寶貝攻擊對方的數碼寶貝。",
                "【我方的回合结束时】[每回合1次]若我方持有3张或更多安防卡牌，则直到回合结束为止，对方1只数码宝贝的DP-6000。若我方持有的安防卡牌不多于3张，则《恢复+1〈卡组〉》。此后，可以用我方的1只数码宝贝攻击对方数码宝贝。",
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
                "[All Turns] [Once Per Turn] When a card is removed from your security stack, if this Digimon has [Fenriloogamon] in its name, 1 of your opponent's Digimon gets -8000 DP for the turn.",
                "【お互いのターン】[ターンに1回]自分のセキュリティが減ったとき、このデジモンが名称に「フェンリルガモン」を含むなら、ターン終了まで、相手のデジモン1体をDP-8000。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，若此數碼寶貝的名稱包含「芬里爾狼獸」，在回合結束前，對方1隻數碼寶貝的DP值-8000。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，若此数码宝贝的名称中包含“芬里尔魔狼兽”，则直到回合结束为止，对方1只数码宝贝的DP-8000。",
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
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| end_of_your_turn(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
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

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LEON: CardDef = CardDef {
        number: "T-LEON",
        name: "レオン アレクサンダー",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Fenriloogamon-named carrier-top for the inherited test.
    static FENRIL: CardDef = CardDef {
        number: "T-FEN",
        name: "フェンリルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn digivolve_lines_two_colors_plus_pulsemon_proxy() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Pulsemon)
                    && r.cost == 3
                    && r.level == Some(5))
        );
    }

    // [When Digivolving]: suspend 1 opp; with [Leon Alexander] under it, all opp Digimon get ＜Sec A.-1＞.
    #[test]
    fn digivolving_suspends_and_leon_grants_sec_attack_minus_one() {
        let reg = Registry::new(vec![&CARD, &SRC5, &LEON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 8;
        g.next_iid = 30;
        // The digivolve source (Lv.5 yellow) WITH a [Leon Alexander] under it.
        g.players[0]
            .battle
            .push(inst(1, &["T-LEON", "T-S5"], false));
        g.players[0].hand = vec!["BT17-040".into()];
        g.players[0].deck = vec!["T-S5".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("foe")
                .suspended,
            "opp suspended"
        );
        // ＜Security A. -1＞ on the opponent's Digimon (the aura grants the keyword on its side).
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "the opponent's Digimon gained ＜Security A. -1＞ (Leon aura)"
        );
        // Regression: the aura is OWNED by the Kazuchimon controller and lands via
        // `side: Opponent` — not the old `controller: 1 - pid` flip (which mis-attributed the
        // owner). Revert the flip → controller reads 1 / side reads Own → this fails.
        let aura = c.timed_auras().last().expect("the Leon aura is live");
        assert_eq!(aura.controller, 0, "the aura belongs to the activator");
        assert_eq!(
            aura.side,
            AuraSide::Opponent,
            "it lands on the opponent's board via `side`, not a flipped controller"
        );
    }

    // [End of Your Turn]: exactly 3 security → BOTH branches (-6000 + ＜Recovery+1＞), then may attack.
    #[test]
    fn eot_exactly_three_security_fires_both_then_attack() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 30;
        // Kazuchimon (unsuspended → an able attacker) on TOP of its Lv.5 source — the
        // [End of Your Turn] box is `ActiveAt::Top`, so BT17-040 must be the top card.
        g.players[0]
            .battle
            .push(inst(1, &["T-S5", "BT17-040"], false));
        g.players[0].security = vec!["T-FILL".into(); 3]; // exactly 3
        g.players[0].deck = vec!["T-FILL".into(); 3]; // for ＜Recovery +1＞
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        // Advance to the turn end → [End of Your Turn] fires.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the optional attack
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        // -6000 branch (≥3) applied → 8000 - 6000 = 2000 effective DP this turn.
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "≥3 security → -6000 DP"
        );
        // ＜Recovery +1＞ branch (≤3) → security grew by 1.
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "≤3 security → ＜Recovery +1＞ (both at exactly 3)"
        );
    }

    #[test]
    fn eot_recovers_before_cross_zero_digimon_attack_choice() {
        for attack in [false, true] {
            let reg = Registry::new(vec![&CARD, &SRC5, &FOE, &FILL]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 3;
            g.next_iid = 20;
            g.players[0]
                .battle
                .push(inst(1, &["T-S5", "BT17-040"], false));
            g.players[0].security = vec!["T-FILL".into(); 3];
            g.players[0].deck = vec!["T-FILL".into(); 3];
            g.players[1].battle.push(inst(10, &["T-FOE"], true));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Pass);
            let mut saw_attack = false;
            for _ in 0..20 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    DecisionKind::ChooseDigimon { options, min, .. } if options == vec![1] => {
                        saw_attack = true;
                        assert_eq!(min, 0);
                        assert_eq!(e.game().players[0].security.len(), 4);
                        assert_eq!(crate::effective_dp(e.game(), &reg, 10), 2000);
                        e.answer_choice(Answer::Iids(if attack { vec![1] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    DecisionKind::ChooseMode {
                        labels,
                        target_iids,
                        ..
                    } if target_iids.iter().any(Option::is_some) => {
                        assert!(!labels.iter().any(|label| label.en == "player"));
                        assert_eq!(
                            target_iids.iter().flatten().copied().collect::<Vec<_>>(),
                            vec![10]
                        );
                        let index = target_iids.iter().position(|iid| *iid == Some(10)).unwrap();
                        e.answer_choice(Answer::Number(index as i32))
                    }
                    DecisionKind::ChooseMode { .. } => break,
                    kind => panic!("unexpected question: {kind:?}"),
                };
            }
            assert!(saw_attack);
            assert_eq!(e.game().players[0].security.len(), 4);
            assert_eq!(
                e.events()
                    .iter()
                    .any(|event| matches!(event, ClientEvent::AttackDeclared { .. })),
                attack
            );
            assert_eq!(
                e.game().players[1].battle.iter().any(|i| i.iid == 10),
                !attack
            );
        }
    }

    // inherited [All Turns][OPT]: a security removal while the carrier is named [Fenriloogamon] →
    // 1 opp Digimon -8000 DP.
    #[test]
    fn inherited_security_removed_debuffs_when_fenriloogamon() {
        // A controller [Main] that trashes its own security top (drives WhenSecurityRemoved).
        static SECTRASH: CardDef = CardDef {
            number: "T-ST",
            name: "Sectrashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |c| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop {
                                player: c.controller,
                                n: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FENRIL, &SECTRASH, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        // Kazuchimon buried under a [Fenriloogamon] top (inherited box live + name gate satisfied).
        g.players[0]
            .battle
            .push(inst(1, &["BT17-040", "T-FEN"], false));
        g.players[0].battle.push(inst(2, &["T-ST"], false)); // the security-trasher
        g.players[0].security = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // 8000 - 8000 = 0 effective DP this turn (the foe is then a §17 DpZero deletion candidate, but
        // the assertion here is the debuff landed; check it's at or below 0).
        assert!(
            crate::effective_dp(c, &reg, 10) <= 0
                || !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[Fenriloogamon] security-removed → opp -8000 DP (deleted at 0 DP or DP ≤ 0)"
        );
    }
}
