//! BT21-029 Medusamon（メデューサモン） — Digimon / Red / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Dragonkin]·[LIBERATOR].
//! Digivolve: Red Lv.5: Cost 4.
//! [Effect]
//!   ＜Security A. +1＞ ＜Progress＞ (While attacking, your opponent's effects don't affect this Digimon.)
//!   [When Digivolving] [End of Attack] [Once Per Turn] You may delete 1 of your opponent's lowest DP
//!     Digimon.
//!   [All Turns] [Once Per Turn] When any of your opponent's Digimon are deleted or their security
//!     stack is removed from, they play 1 [Petrification] Token. (Digimon/white/3000 DP/[Your Turn]
//!     This Digimon can't suspend. [On Deletion] Trash your top security card.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4538, Q4539, §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_029::DELETE_GATE;
use crate::decision::prompt::catalog::bt21_029::DELETE_PICK;

/// `[When Digivolving][End of Attack][Once Per Turn]` (one combined box,): you MAY
/// delete 1 of the opponent's lowest-DP Digimon.
fn delete_lowest_optional(ctx: &ActivationCtx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if opps.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        // Ruling 57 invariant A (§2-5-3 / Q6480 / Q6267): a DP-LESS Digimon has no DP, so it
        // neither sets nor ties the extreme — and with no DP-bearing opponent there is no
        // lowest DP at all, so nothing is deleted. `unwrap_or(0)` was a sentinel for that
        // case, not a DP.
        let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
        if !min_dp.exists() {
            return Ok(Outcome::Nothing);
        }
        let lowest: Vec<Iid> = opps
            .into_iter()
            .filter(|iid| ctx.dp(iid) == min_dp)
            .collect();
        let Some(target) = ctx
            .pick_from_iids_prompt(lowest, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][Once Per Turn]` (`When::OnAnyDeletionOrSecurityRemoved`,): when an
/// OPPONENT's Digimon is deleted OR their security stack is removed from, they play a token —
/// ONE combined box, so the printed [Once Per Turn] spans BOTH trigger kinds (one token a turn
/// total, not one per kind). Branches on the carried event.
fn token_on_opp_deletion_or_security_removed(ctx: &Ctx) -> RunResult {
    match &ctx.event {
        // "any of your OPPONENT's Digimon [are deleted]" — the deleted card was an
        // opponent-owned Digimon.
        Event::Deleted { members } => {
            if !members.iter().any(|m| {
                m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon)
            }) {
                return Ok(Outcome::Nothing);
            }
            Ok(create_opp_token(ctx))
        }
        // "or THEIR security stack is removed from" — the opponent's.
        Event::SecurityRemoved { players, .. } => {
            if !players.contains(&(1 - ctx.controller)) {
                return Ok(Outcome::Nothing);
            }
            Ok(create_opp_token(ctx))
        }
        _ => Ok(Outcome::Nothing),
    }
}

/// "they play 1 [Petrification] Token" — the token enters the OPPONENT's field (Q4538). Mandatory.
fn create_opp_token(ctx: &Ctx) -> Outcome {
    Outcome::Sequence(vec![Op::CreateToken {
        player: 1 - ctx.controller,
        token: "BT21-Petrification-Token".into(),
        count: 1,
    }])
}

pub static CARD: CardDef = CardDef {
    number: "BT21-029",
    name: "メデューサモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::LIBERATOR],
    // N8: ＜Progress＞ — engine-fixed opponent-effect immunity scoped to this card's own
    // attack window (`Sim::immune_to_current_effect`); ＜Security Attack +1＞ is the printed icon.
    properties: &[Property::SecurityAttack(1), Property::Progress],
    // Each printed box is ONE combined effect — the [Once Per Turn] spans both timings
    // of its box under a single §15-14-1 key.
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [End of Attack] [Once Per Turn]",
                "【進化時】【アタック終了時】[ターンに1回]",
                "【進化時】【攻擊結束時】［每回合1次］",
                "【进化时】【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [End of Attack] [Once Per Turn] You may delete 1 of your opponent's lowest DP Digimon.",
                "【進化時】【アタック終了時】[ターンに1回]最もDPの低い相手のデジモン1体を消滅できる。",
                "【進化時】【攻擊結束時】［每回合1次］可以消滅對方1隻DP值最低的數碼寶貝。",
                "【进化时】【攻击结束时】[每回合1次]可以消灭对方1只DP最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon are deleted or their security stack is removed from, they play 1 [Petrification] Token. (Digimon/white/3000 DP/[Your Turn] This Digimon can't suspend. [On Deletion] Trash your top security card.)",
                "【お互いのターン】[ターンに1回]相手のデジモンが消滅したときか相手のセキュリティが減ったとき、相手は「石化」（デジモン・白・DP3000・【自分のターン】このデジモンはレストできない。【消滅時】自分のセキュリティを上から1枚破棄する。）トークン1体を登場させる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝消滅時或對方安全區卡片減少時，對方使1隻「石化」（數碼寶貝・白・DP3000・【我方回合】此數碼寶貝無法休息。【消滅時】從我方安全區最上面廢除1張卡片。）的指示物登場。",
                "【双方的回合】[每回合1次]当对方的数码宝贝被消灭时，或对方的安防卡牌减少时，对方登场1只“石化”（数码宝贝·白色·DP3000·【我方的回合】此数码宝贝无法转换为休息状态。【消灭时】丢弃我方安防区最上方的1张卡牌。）的替代卡。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolvingOrEndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| delete_lowest_optional(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletionOrSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| token_on_opp_deletion_or_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: opt-in delete of the lowest-DP opponent (the 2000, not the 11000).
    #[test]
    fn when_digivolving_deletes_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"], false)); // Lv.5 red source
        g.players[0].hand = vec!["BT21-029".into()];
        g.players[0].deck = vec!["T-S5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-LOW"], false)); // 2000 — lowest
        g.players[1].battle.push(inst(11, &["T-HIGH"], false)); // 11000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 2000-DP (lowest) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000-DP survives"
        );
    }

    // An inert security Option: no [Security] effect, no battle — the check just trashes it, so
    // the attack no longer wins outright (§1-2 would end the game before [End of Attack] fires;
    // BT12-016 precedent).
    static SEC_INERT_029: CardDef = CardDef {
        number: "T-SEC029",
        name: "T-SEC029",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    // [End of Attack]: opt-in delete of the lowest-DP opponent (separate effect slot, no digivolve).
    #[test]
    fn end_of_attack_deletes_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_HIGH, &SEC_INERT_029]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-029"], false));
        g.players[1].battle.push(inst(10, &["T-LOW"], false)); // 2000 — lowest
        g.players[1].battle.push(inst(11, &["T-HIGH"], false)); // 11000
        g.players[1].security = vec!["T-SEC029".into()]; // keep the game undecided (§1-2)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 2000-DP (lowest) was deleted at end of attack"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000-DP survives"
        );
    }

    // [All Turns] `When::WhenSecurityRemoved`: when the opponent's security stack is removed from
    // (here their sole security card is trashed by the attack), the opponent gains a [Petrification]
    // Token — a SEPARATE effect slot from the OnAnyDeletion box.
    #[test]
    fn opp_security_removed_plays_token_on_opp_field() {
        let token = crate::cards::card("BT21-Petrification-Token").expect("token registered");
        let reg = Registry::new(vec![&CARD, &OPP_LOW, token]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-029"], false));
        g.players[1].security = vec!["T-LOW".into()]; // the sole (weak) security card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline any optional deletes
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the opponent's sole security card was removed"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-Petrification-Token")),
            "the opponent gained a [Petrification] Token on their own field"
        );
    }

    // [All Turns]: when an opponent Digimon is deleted, the opponent gains a [Petrification] Token.
    #[test]
    fn opp_digimon_deleted_plays_token_on_opp_field() {
        // A helper whose [Main] deletes a chosen opponent Digimon (fires OnAnyDeletion board-wide).
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let token = crate::cards::card("BT21-Petrification-Token").expect("token registered");
        let reg = Registry::new(vec![&CARD, &DELETER, &OPP_LOW, token]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // p0 fields Medusamon + a deleter; p1 (the opponent) fields a Digimon to delete.
        g.players[0].battle.push(inst(1, &["BT21-029"], false));
        g.players[0].battle.push(inst(2, &["T-DEL"], false));
        g.players[1].battle.push(inst(10, &["T-LOW"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-Petrification-Token")),
            "the opponent gained a [Petrification] Token on their own field"
        );
    }

    // Regression: the delete-lowest box's [Once Per Turn] spans BOTH timings of the ONE
    // combined `[When Digivolving][End of Attack]` effect — a digivolve-delete spends the
    // attack-end use the same turn. Revert to the split two-effect authoring → the [End of
    // Attack] half fires a second delete → this fails.
    #[test]
    fn delete_opt_key_spans_digivolve_and_attack_end() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_LOW, &OPP_HIGH, &SEC_INERT_029]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        let mut src = inst(1, &["T-S5"], false); // Lv.5 red source
        src.entered_turn = 0; // not summoning-sick → may attack after digivolving
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT21-029".into()];
        g.players[0].deck = vec!["T-S5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-LOW"], false)); // 2000 — the digivolve-delete target
        g.players[1].battle.push(inst(11, &["T-HIGH"], false)); // 11000 — must SURVIVE the attack end
        g.players[1].security = vec!["T-SEC029".into(); 2]; // inert checks keep the game undecided
        let mut e = Engine::new(g, &reg);
        // Digivolve; ACCEPT the delete (burns the box's single OPT key on the 2000).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the digivolve-delete landed on the 2000"
        );
        // Same turn: attack the player. The [End of Attack] half must NOT offer a second delete
        // (one OPT key) — the driver would accept it and delete the 11000.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "one OPT key across both timings: no second delete at [End of Attack]"
        );
    }

    // Regression: the token box's [Once Per Turn] spans BOTH trigger kinds of the ONE
    // combined `OnAnyDeletion + WhenSecurityRemoved` effect — one token a turn TOTAL. Same turn:
    // an opponent Digimon deletion mints the token, then removing their security must NOT mint a
    // second. Revert to the split two-effect authoring (one key per kind) → 2 tokens → fails.
    #[test]
    fn token_opt_key_spans_deletion_and_security_removal() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(
                            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                                Some(iid) => {
                                    crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                        iid: ctx.game.test_reference(iid),
                                    }])
                                }
                                None => crate::OutcomeData::Nothing,
                            },
                        )
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let token = crate::cards::card("BT21-Petrification-Token").expect("token registered");
        let reg = Registry::new(vec![&CARD, &DELETER, &OPP_LOW, &SEC_INERT_029, token]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-029"], false));
        g.players[0].battle.push(inst(2, &["T-DEL"], false));
        g.players[1].battle.push(inst(10, &["T-LOW"], false)); // the deletion trigger
        g.players[1].security = vec!["T-SEC029".into(); 2]; // the security-removal trigger (inert)
        let count_tokens = |c: &Game| {
            c.players[1]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("BT21-Petrification-Token"))
                .count()
        };
        let mut e = Engine::new(g, &reg);
        // Trigger kind 1: delete the opponent's Digimon → one token.
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            count_tokens(e.committed()),
            1,
            "the deletion minted the token"
        );
        // Trigger kind 2 (same turn): Medusamon's attack removes their security — the combined
        // box's one OPT key is spent, so NO second token.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].security.len() < 2,
            "the attack removed from their security stack"
        );
        assert_eq!(
            count_tokens(c),
            1,
            "one OPT key across both trigger kinds: no second token"
        );
    }

    /// A test-only Digimon whose `[Main]` deletes a chosen opponent Digimon — the deletion that
    /// fires the token box, carrying no play-lock of its own.
    static PLAIN_DELETER: CardDef = CardDef {
        number: "T-PDEL",
        name: "PlainDeletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    /// Is a [Petrification] Token anywhere on either field?
    fn a_token_is_out(g: &Game) -> bool {
        g.players
            .iter()
            .flat_map(|pl| pl.battle.iter())
            .any(|i| i.stack_top().map(String::as_str) == Some("BT21-Petrification-Token"))
    }

    // Q4539: on the very turn the CONTROLLER used Crimson Blaze — which bars the OPPONENT from
    // effect-plays — the token still enters. This effect plays one of the controller's own cards,
    // so the play-locks are read against them, not against the side the token lands on. (Crimson
    // Blaze is also the deletion that fires the box: the lock is set before the deletes, printed
    // order.)
    #[test]
    fn a_lock_on_the_opponent_does_not_stop_the_token() {
        let token = crate::cards::card("BT21-Petrification-Token").expect("token registered");
        let reg = Registry::new(vec![
            &CARD,
            &OPP_LOW,
            token,
            crate::cards::card("BT8-097").expect("BT8-097 registered"),
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-029"], false)); // §4-22: the Option's red card
        g.players[0].hand = vec!["BT8-097".into()];
        g.players[1].battle.push(inst(10, &["T-LOW"], false)); // 2000 DP ⇒ Crimson Blaze deletes it
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.cant_play_digimon_by_effect,
            Some(1),
            "Crimson Blaze locked the opponent, not the token's controller"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-Petrification-Token")),
            "the token entered the locked opponent's field"
        );
    }

    // Q1831/Q1832: "Players can't play Digimon by effects" binds BOTH players, so it holds the
    // controller — the one playing the token — whichever field Pillomon stands on.
    #[test]
    fn a_symmetric_effect_play_lock_stops_the_token() {
        let token = crate::cards::card("BT21-Petrification-Token").expect("token registered");
        let reg = Registry::new(vec![
            &CARD,
            &PLAIN_DELETER,
            &OPP_LOW,
            token,
            crate::cards::card("BT9-033").expect("BT9-033 registered"),
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-029"], false));
        g.players[0].battle.push(inst(2, &["T-PDEL"], false));
        g.players[0].battle.push(inst(3, &["BT9-033"], false)); // no effect-plays for anyone
        g.players[1].battle.push(inst(10, &["T-LOW"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            e.refusals()
                .contains(&Refusal::new(None, FailReason::PlayerLocked)),
            "the lock refused the token's play: {:?}",
            e.refusals()
        );
        assert!(!a_token_is_out(e.committed()), "no token on either field");
    }

    // Q2381 read through the same door: Dinorexmon's aura bars ITS controller's OPPONENTS from
    // playing Digimon of 6000 DP or less, and the player doing this play is the token's controller
    // — so the 3000-DP token is barred by the opponent's own board.
    #[test]
    fn a_dp_threshold_lock_aimed_at_the_controller_stops_the_token() {
        let token = crate::cards::card("BT21-Petrification-Token").expect("token registered");
        let reg = Registry::new(vec![
            &CARD,
            &PLAIN_DELETER,
            &OPP_LOW,
            token,
            crate::cards::card("BT14-017").expect("BT14-017 registered"),
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4; // "while your opponent has 1 or more memory" — the controller's, ≥1
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-029"], false));
        g.players[0].battle.push(inst(2, &["T-PDEL"], false));
        g.players[1].battle.push(inst(10, &["T-LOW"], false));
        g.players[1].battle.push(inst(11, &["BT14-017"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            e.refusals()
                .contains(&Refusal::new(None, FailReason::PlayerLocked)),
            "the DP threshold refused the token's play: {:?}",
            e.refusals()
        );
        assert!(!a_token_is_out(e.committed()), "no token on either field");
    }
}
