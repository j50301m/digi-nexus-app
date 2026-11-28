//! BT17-036 Boutmon（バウトモン） — Digimon / Yellow,Green / Lv.5 / DP 7000 / play 7 / digivolve Yellow,Green 4
//!   from Lv.4 / Ultimate / Vaccine / [Beastkin]/[Abadin Electronics].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Pulsemon] in text: Cost 3
//!         [All Turns] [Once Per Turn] When this Digimon would leave the battle area by an
//!           opponent's effect, by trashing the top card of your security stack, prevent it from
//!           leaving.
//!         [All Turns] [Once Per Turn] When an effect trashes from your security stack, this
//!           Digimon with [Leon Alexander] in its digivolution cards may digivolve into a Digimon
//!           card with [Pulsemon] in its text in the hand without paying the cost.
//! Inherited: [End of Attack] [Once Per Turn] If this Digimon has [Pulsemon] in its text, by
//!           trashing the top card of your security stack, unsuspend this Digimon.
//! Security: (none)

use crate::card_query::catalog::bt17_036 as query;
use crate::cards::card_bt16_023::PULSEMON_EOA_UNSUSPEND_STAGES;

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_036::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt17_036::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt17_036::LEAVE_GATE;

/// W6 `[All Turns][Once Per Turn]` (`When::WouldLeave`): prevent a leave caused by an OPPONENT'S
/// EFFECT, by trashing your own security top.
static WOULD_LEAVE_BY_OPPONENT_EFFECT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave {
            iid,
            by_player,
            battle,
            ..
        } = ctx.event.clone()
        else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // SELF-replacement only (the board sweep delivers `WouldLeave` to other instances too).
        if iid != me {
            return false;
        }
        // "by an opponent's effect": an EFFECT (`by_player == Some(_)`, not a battle leave) caused by
        // the OPPONENT (the controller's opponent).
        if battle || by_player != Some(1 - ctx.controller) {
            return false;
        }
        // §15-7 cost: trash your own security top. Unpayable with no security ⇒ no prevent.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

/// `[All Turns][Once Per Turn]` (`When::WhenSecurityRemoved`): when an effect trashes from YOUR
/// security, this Digimon (if [Leon] is in its digivolution cards) MAY digivolve into a hand
/// [Pulsemon]-text Digimon without paying the cost (reqs still hold).
fn on_security_removed_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved {
        ref players,
        cause: SecurityRemovalCause::EffectTrash,
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "your security stack"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon with [Leon Alexander] in its digivolution cards" — scan the carrier's stack
    // below the top.
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    let has_leon = inst
        .under_cards(ctx.registry)
        .any(|(_, d)| query::NAME_EXACT_1.matches(&d));
    if !has_leon {
        return Ok(Outcome::Nothing);
    }
    // The hand slots this Digimon may digivolve into — the engine's own enumeration, restricted to
    // "a Digimon card with [Pulsemon] in its text" (Q1740: free is not a waiver of the requirements).
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_036::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && crate::card_query::catalog::bt17_036::TEXT_PULSEMON.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            // Q1740: free is not a waiver of the requirements.
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt17_036::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-036",
    name: "バウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Lv.4 w/[Pulsemon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Pulsemon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::ABADIN_ELECTRONICS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] If this Digimon has [Pulsemon] in its text, by trashing the top card of your security stack, unsuspend this Digimon.",
                "【アタック終了時】[ターンに1回]このデジモンに「パルスモン」の記述があるなら、自分のセキュリティを上から1枚破棄することで、このデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］若此數碼寶貝有記載「脈衝獸」，從我方安全區最上面廢除1張卡片，並將此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]若此数码宝贝记述有“脉冲兽”，则可丢弃我方安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area by an opponent's effect, by trashing the top card of your security stack, prevent it from leaving.",
                "【お互いのターン】[ターンに1回]このデジモンが相手の効果でバトルエリアを離れるとき、自分のセキュリティを上から1枚破棄することで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因對方的效果即將離開戰鬥區時，從我方安全區最上面廢除1張卡片，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因对方的效果将要离开战斗区时，可丢弃我方安防区最上方的1张卡牌，并使此数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an effect trashes from your security stack, this Digimon with [Leon Alexander] in its digivolution cards may digivolve into a Digimon card with [Pulsemon] in its text in the hand without paying the cost.",
                "【お互いのターン】[ターンに1回]効果で自分のセキュリティが破棄されたとき、進化元に「レオン アレクサンダー」があるこのデジモンを手札の「パルスモン」の記述があるデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】［每回合1次］我方安全區卡片因效果被廢除時，進化元中有「列昂・亞歷山大」的此數碼寶貝不需耗費消耗值即可進化成手牌中有記載「脈衝獸」的數碼寶貝卡。",
                "【双方的回合】[每回合1次]当我方的安防卡牌因效果被丢弃时，可以不支付费用将进化源中存在“列昂·亚历山大”的此数码宝贝进化成手牌中记述有“脉冲兽”的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_LEAVE_BY_OPPONENT_EFFECT_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed_digivolve(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PULSEMON_EOA_UNSUSPEND_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                inherited_pulsemon_condition(
                    ctx,
                    &crate::card_query::catalog::bt17_036::TEXT_PULSEMON,
                )
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LEON: CardDef = CardDef {
        number: "T-LEON",
        name: "レオン アレクサンダー",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A hand [Pulsemon]-text Lv.6 Digimon whose line accepts a Lv.5 yellow/green source.
    static PULSE_LV6: CardDef = CardDef {
        number: "BT16-080", // Shroudmon — [Pulsemon] in text by number
        name: "シュラウドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The same kind of hand target, but its only line wants a PURPLE Lv.5 — the yellow/green
    // Boutmon never meets it.
    static PULSE_PURPLE: CardDef = CardDef {
        number: "T-PLSP",
        name: "パルスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // An opponent Option that bounces 1 of YOUR Digimon to hand (an opponent-effect leave).
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(t),
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    // An opponent Option that trashes the TOP of the OTHER player's security (drives SecurityRemoved
    // on the controller during the opponent's turn).
    static OPP_MILL: CardDef = CardDef {
        number: "T-OMILL",
        name: "Oppmill",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::TrashSecurityTop {
                        player: 1 - ctx.controller,
                        n: 1,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // W6: an opponent bounce is prevented by trashing your security top.
    #[test]
    fn prevents_opponent_effect_leave_by_trashing_security() {
        let reg = Registry::new(vec![&CARD, &FILLER, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — they bounce
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // p1's side
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-036"]));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        // p1 fields a Blue Digimon so the Blue BOUNCER Option meets its §4-22 colour requirement.
        g.players[1].battle.push(inst(40, &["T-FILL"]));
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Boutmon didn't leave (W6 paid)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "paid: trashed 1 security top"
        );
    }

    // WhenSecurityRemoved: with [Leon] in the digivolution cards, an effect trashing your security
    // lets Boutmon digivolve into a hand [Pulsemon]-text Digimon for free (reqs satisfied).
    #[test]
    fn security_removed_digivolves_into_pulsemon_text_free() {
        let reg = Registry::new(vec![&CARD, &LEON, &FILLER, &PULSE_LV6, &OPP_MILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — their mill trashes your security
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        // Boutmon (top) over Leon → "[Leon] in its digivolution cards"; it's a Lv.5 yellow/green
        // source for the hand Shroudmon (Yellow Lv.5 line).
        g.players[0].battle.push(inst(1, &["T-LEON", "BT17-036"]));
        g.players[0].hand = vec!["BT16-080".into()]; // a Pulsemon-text Lv.6 to digivolve into
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        // p1 fields a Blue Digimon so the Blue OPP_MILL Option meets its §4-22 colour requirement.
        g.players[1].battle.push(inst(40, &["T-FILL"]));
        g.players[1].hand = vec!["T-OMILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-080")),
            "Boutmon digivolved into the [Pulsemon]-text Lv.6 for free"
        );
        assert_eq!(c.memory, -3, "the digivolve was free (no memory paid)");
    }

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements". The only
    // [Pulsemon]-text card in hand wants a PURPLE Lv.5, so nothing digivolves.
    #[test]
    fn a_source_the_printed_line_rejects_does_not_digivolve() {
        let reg = Registry::new(vec![&CARD, &LEON, &FILLER, &PULSE_PURPLE, &OPP_MILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LEON", "BT17-036"]));
        g.players[0].hand = vec!["T-PLSP".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(40, &["T-FILL"]));
        g.players[1].hand = vec!["T-OMILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Boutmon");
        assert_eq!(me.stack(), ["T-LEON", "BT17-036"]);
        assert_eq!(c.players[0].hand, ["T-PLSP"]);
        assert_eq!(c.memory, -3);
    }

    // box2 inherited [End of Attack][OPT] (shared `card_bt16_023::pulsemon_eoa_unsuspend`): buried
    // (so [Pulsemon]-in-text applies to the carrier), attacking suspends it, then accepting the
    // trash-security-top gate unsuspends it.
    #[test]
    fn inherited_eoa_unsuspends_by_trashing_security() {
        // §4-23-2: a Digimon's text is its TOP card's, so the top is what makes the buried
        // inherited box's own [Pulsemon] condition true.
        static TOP: CardDef = CardDef {
            number: "BT16-047", // Achillesmon — on the [Pulsemon] text list, not named for it
            name: "アキレウスモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-036", "BT16-047"]));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            // §15-7-4: the shared box opens with its activation gate — yes pays the security top.
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("attacker")
                .suspended,
            "[End of Attack] unsuspended the attacker"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "paid: trashed 1 own security top"
        );
    }

    /// §4-23-2: the [Pulsemon] text sits on the BURIED card, so it is that card's text and not
    /// the Digimon's — the inherited box's own condition is not met and the attack ends quietly.
    #[test]
    fn a_buried_pulsemon_text_card_does_not_open_the_inherited_box() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-036", "T-TOP"]));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            // §15-7-4: the shared box opens with its activation gate — yes pays the security top.
            &[],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(
            me.suspended,
            "the inherited box never opened, so nothing unsuspended it"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "and nothing was paid for it"
        );
    }
}
