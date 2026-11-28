//! BT8-081 Rasenmon: Fury Mode（ラセンモン：激昂モード） — Purple Digimon, Lv.6, DP 13000, play cost 11, Mega,
//! [Mysterious Beast], Data.
//! Digivolve: Lv.5: Cost 3.
//! Effect: [End of Attack] You may digivolve this Digimon into a [Rasenmon] in your hand, ignoring
//!         its digivolution requirements and without paying its digivolution cost.
//!         [End of Your Turn] Trash the top card of your security stack.
//! Inherited: [Your Turn] When this card is trashed as a digivolution card by [Rasenmon]'s effect,
//!            unsuspend 1 of your Digimon and it gets +3000 DP for the turn.
//! Security: (none)

use crate::card_query::catalog::bt8_081 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_081::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt8_081::DIGIVOLVE_PICK;

fn end_of_attack(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Candidate hand cards: a Digimon named [Rasenmon] (alias-aware). Carry the real hand index so the
    // pick maps back correctly even with duplicate copies.
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::bt8_081::IGNORE_ALL.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| query::PRINTED_1.matches(&d),
        )
        .into_iter()
        .map(|i| (i, ctx.game.own_hand()[i].clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // no [Rasenmon] in hand → the optional clause is skipped
    }
    // Single optional "you may digivolve 1": labeled yes/no gate first, then a mandatory labeled pick.
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = cands.get(j).cloned() else {
            return Ok(Outcome::Nothing);
        };
        // "ignoring its digivolution requirements and without paying its digivolution cost" — the M3
        // ignore-reqs op at cost 0. Fury Mode (self) becomes the digivolution card under the [Rasenmon].
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt8_081::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn end_of_your_turn(ctx: &Ctx) -> RunResult {
    // Dispatched only to the turn player (`emit_turn_player_trigger`), but keep the gate defensive.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "Trash the top card of YOUR security stack."
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: ctx.controller,
        n: 1,
    }]))
}

use crate::decision::prompt::catalog::bt8_081::TRASH_PICK;

fn inherited_trashed(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { by: Some(by), .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // B: the effective executing host immediately before the trash supplies the named effect.
    if ctx.game.turn() != ctx.controller
        || !by
            .actor_facts
            .as_ref()
            .is_some_and(|host| host.is_digimon && host.matches_name(&query::PRINTED_1))
    {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &TRASH_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::Unsuspend { iid: iid.clone() },
        Op::ModifyDp {
            iid,
            delta: 3000,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-081",
    name: "ラセンモン：激昂モード",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(11),
    // Oracle digivolve line: "PurpleYellow 3 from Lv.5" — a Lv.5 source must be purple OR yellow
    // (§8-1-2-1), encoded as TWO single-colour lines (the ST10-04 convention; `digivolve_line_ok`
    // ANDs a line's `colors`, so `&[Purple, Yellow]` would wrongly demand a dual-colour source).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::MYSTERIOUS_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] Trash the top card of your security stack.",
                "【自分のターン終了時】自分のセキュリティを上から1枚破棄する。",
                "【我方回合結束時】從我方安全區最上面廢除1張卡片。",
                "【我方的回合结束时】丢弃我方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] You may digivolve this Digimon into a [Rasenmon] in your hand, ignoring its digivolution requirements and without paying its digivolution cost.",
                "【アタック終了時】このデジモンから、自分の手札の「ラセンモン」に進化条件を無視してコストを支払わず進化できる。",
                "【攻擊結束時】此數碼寶貝可無視我方手牌中「螺旋獸」的進化條件，不需耗費消耗值即可進化。",
                "【攻击结束时】可以无视进化条件，不支付费用将此数码宝贝进化成我方手牌中的“螺旋兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this card is trashed as a digivolution card by [Rasenmon]'s effect, unsuspend 1 of your Digimon and it gets +3000 DP for the turn.",
                "【自分のターン】このカードが「ラセンモン」の効果で進化元から破棄されたとき、自分のデジモン1体をアクティブにし、このターンの間、DP+3000。",
                "【我方回合】此張卡片因「螺旋獸」效果而從進化元中被廢除時，將我方1隻數碼寶貝置為活動狀態，在這個回合，DP值+3000。",
                "【我方的回合】当此卡牌因“螺旋兽”的效果而从进化源中被丢弃时，将我方的1只数码宝贝转换为活跃状态，且本回合中，DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack(ctx),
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
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_trashed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The [Rasenmon] this Fury Mode can digivolve INTO (in hand). Its printed reqs would NOT accept a
    // Lv.6 source, proving the ignore-reqs path bypasses them.
    static RASENMON: CardDef = CardDef {
        number: "T-RASEN",
        name: "ラセンモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A weak opponent Digimon Fury Mode can attack (and survive) to reach [End of Attack].
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn real_kokuwamon_suppresses_the_ignore_requirements_selection() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt7_040::CARD,
            &crate::cards::card_bt8_059::CARD,
            &crate::cards::card_bt3_079::CARD,
        ]);
        for locked in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 3;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &["BT8-081"], false));
            g.players[0].hand = vec!["BT7-040".into()];
            g.players[0].deck = vec!["BT3-079".into(); 3];
            g.players[1].battle.push(inst(2, &["BT3-079"], true));
            if locked {
                g.players[1].battle.push(inst(3, &["BT8-059"], false));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            });
            let mut offered = false;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                r = match kind {
                    DecisionKind::ChooseCards { options, .. } => {
                        offered = true;
                        assert!(
                            !locked,
                            "Kokuwamon prohibits the operation, so no target should be offered"
                        );
                        assert_eq!(options, ["BT7-040"]);
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(offered, !locked);
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(if locked { "BT8-081" } else { "BT7-040" })
            );
            assert_eq!(
                e.committed().memory,
                3,
                "without paying also waives Rasenmon's dynamic cost"
            );
        }
    }

    // box1 [End of Attack]: after Fury Mode attacks a suspended opponent Digimon, it may digivolve
    // into the [Rasenmon] in hand for free, ignoring reqs (Fury Mode goes under the new top).
    #[test]
    fn end_of_attack_digivolves_into_rasenmon_in_hand() {
        let reg = Registry::new(vec![&CARD, &RASENMON, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT8-081"], false)); // Fury Mode (the attacker)
        g.players[0].hand = vec!["T-RASEN".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw after the digivolve
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // a suspended target to attack
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // yes, digivolve at end of attack
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(options.iter().any(|c| c == "T-RASEN"));
                    let idx = options.iter().position(|c| c == "T-RASEN").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-RASEN"),
            "digivolved into [Rasenmon]"
        );
        assert!(
            me.stack().iter().any(|x| x == "BT8-081"),
            "Fury Mode is now a digivolution card under the [Rasenmon]"
        );
        // "without paying its digivolution cost": memory unchanged by the digivolve (the §8-1-3 draw
        // doesn't touch memory; the attack itself spends none here).
        assert_eq!(
            c.memory, mem_before,
            "the digivolve cost was waived (cost 0)"
        );
        // The [Rasenmon] left the hand (it stacked onto Fury Mode). The §8-1-3 draw-1 bonus then put
        // 1 deck card (a filler) into the hand, so the hand isn't empty — just free of [Rasenmon].
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-RASEN"),
            "the [Rasenmon] left the hand"
        );
    }

    // box1: declining the gate leaves Fury Mode as-is (no digivolve).
    #[test]
    fn end_of_attack_decline_keeps_fury_mode() {
        let reg = Registry::new(vec![&CARD, &RASENMON, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT8-081"], false));
        g.players[0].hand = vec!["T-RASEN".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the digivolve
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT8-081"),
            "still Fury Mode (declined)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RASEN"),
            "the [Rasenmon] stayed in hand"
        );
    }

    // box2 [End of Your Turn]: Fury Mode trashes the top of its OWN security stack at the genuine
    // turn handover.
    #[test]
    fn end_of_your_turn_trashes_own_security_top() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn; Pass takes it to the genuine end (p0 is the turn player)
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3; // deep on p0's side so Pass flips immediately
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT8-081"], false));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()]; // p0's own security: 2
        g.players[1].security = vec!["T-FILL".into()]; // opponent security untouched
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline any incidental prompt at handover
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "Fury Mode trashed the top of its OWN security at end of turn"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's security is untouched"
        );
    }
}
