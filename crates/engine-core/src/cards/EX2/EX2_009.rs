//! EX2-009 Growlmon（グラウモン） — Digimon / Red / Lv.4 / DP 5000 / play 6 / Champion / Virus / [Dark Dragon].
//! Digivolve: Red Lv.3: Cost 2.
//! [Effect]
//!   [When Attacking] Delete 1 of your opponent's Digimon with 2000 DP or less. If you have a red
//!     Tamer in play, delete 1 of your opponent's Digimon with 4000 DP or less instead.
//! [Inherited]
//!   [When Attacking][Once Per Turn] If this Digimon has [Growlmon] or [Gallantmon] in its name,
//!     delete 1 of your opponent's Digimon with 3000 DP or less.
//! [Security] (none)

use crate::card_query::catalog::ex2_009 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_009::ATTACK_DELETE_PROMPT;
use crate::decision::prompt::catalog::ex2_009::INHERITED_DELETE_PROMPT;

/// "you have a red Tamer in play" — a battle-area Tamer that IS red now (§2-2 `has_color`, the
/// live view): a Tamer recoloured red by an effect counts — the very read exists to fix.
fn is_red_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.has_color(Color::Red)
}
fn controls_red_tamer(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, is_red_tamer)
}

fn when_attacking_delete(ctx: &Ctx) -> RunResult {
    // 4000 "instead" with a red Tamer, else 2000; plus the live DP-deletion-cap bonus (Q3291).
    let base: i32 = if controls_red_tamer(ctx) { 4000 } else { 2000 };
    let cap = CardNumber::new(base).plus(ctx.dp_deletion_cap_bonus());
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(cap),
        false,
        &ATTACK_DELETE_PROMPT,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

fn inherited_when_attacking_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !(ctx.matches_name(&me, &query::NAME_CONTAINS_GROWLMON)
        || ctx.matches_name(&me, &query::NAME_CONTAINS_GALLANTMON))
    {
        return Ok(Outcome::Nothing);
    }
    let cap = CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus());
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(cap),
        false,
        &INHERITED_DELETE_PROMPT,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX2-009",
    name: "グラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Delete 1 of your opponent's Digimon with 2000 DP or less. If you have a red Tamer in play, delete 1 of your opponent's Digimon with 4000 DP or less instead.",
                "【アタック時】DP2000以下の相手のデジモン1体を消滅させる。赤の自分のテイマーがいるとき、代わりにDP4000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】消滅對方1隻DP值2000以下的數碼寶貝。場上存在我方紅色馴獸師時，則消滅對方1隻DP值4000以下的數碼寶貝。",
                "【攻击时】消灭对方1只DP不高于2000的数码宝贝。当我方的场上存在红色驯兽师时，则效果改为消灭对方1只DP不高于4000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has [Growlmon] or [Gallantmon] in its name, delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【アタック時】［ターンに1回］このデジモンが名称に「グラウモン」か「デュークモン」を含むとき、DP3000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］此數碼寶貝名稱包含「古拉獸」或「紅蓮騎士獸」時，消滅對方1隻DP值3000以下的數碼寶貝。",
                "【攻击时】[每回合1次]当此数码宝贝的名称中包含“古拉兽”或“公爵兽”时，消灭对方1只DP不高于3000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DP3000: CardDef = CardDef {
        number: "T-3K",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTAMER",
        name: "松田啓人",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // No red Tamer: cap 2000 → the 3000 foe is NOT deletable (no-op).
    #[test]
    fn attack_without_red_tamer_cannot_delete_3000() {
        let reg = Registry::new(vec![&CARD, &DP3000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-009"]));
        g.players[1].battle.push(inst(10, &["T-3K"]));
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
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "3000 foe survives a 2000 cap without a red Tamer"
        );
    }

    // A carrier whose printed name contains [Growlmon] — the inherited box's name gate open.
    static CARRIER_GROWL: CardDef = CardDef {
        number: "T-WGROW",
        name: "メガログラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // …and one whose name matches neither [Growlmon] nor [Gallantmon] — the gate shut.
    static CARRIER_OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    // Inherited box (effect index 1): buried under a [Growlmon]-named carrier, attacking deletes the
    // opponent's 3000 DP Digimon. The printed [When Attacking] box (index 0) cannot fire here —
    // EX2-009 is a digivolution card, not the top.
    #[test]
    fn inherited_attack_deletes_3000_under_growlmon_carrier() {
        let reg = Registry::new(vec![&CARD, &DP3000, &CARRIER_GROWL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-009", "T-WGROW"])); // EX2-009 = digivolution card
        g.players[1].battle.push(inst(10, &["T-3K"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])], // the inherited box's ≤3000 delete target
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the inherited ≤3000 delete resolved off the carrier's attack"
        );
    }

    // Same board, a carrier named neither [Growlmon] nor [Gallantmon]: the inherited box no-ops.
    #[test]
    fn inherited_attack_name_gate_shut_keeps_3000() {
        let reg = Registry::new(vec![&CARD, &DP3000, &CARRIER_OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-009", "T-OTHER"]));
        g.players[1].battle.push(inst(10, &["T-3K"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no [Growlmon]/[Gallantmon] in the carrier's name ⇒ nothing is deleted"
        );
    }

    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTAMER",
        name: "李健良",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    //  flagship: "if you have a red Tamer in play" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer, so the
    // cap is 4000 "instead" and the 3000 foe is deleted. (The printed read answered "blue": cap
    // 2000, the foe survived — one fewer deletion for the player.)
    #[test]
    fn attack_with_a_tamer_that_is_red_only_by_effect_deletes_3000() {
        let reg = Registry::new(vec![&CARD, &DP3000, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-009"]));
        let mut tamer = inst(2, &["T-BTAMER"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(inst(10, &["T-3K"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the Tamer is red NOW ⇒ cap 4000 ⇒ the 3000 foe was deleted"
        );
    }

    // Red Tamer in play: cap 4000 → the 3000 foe IS deletable.
    #[test]
    fn attack_with_red_tamer_deletes_3000() {
        let reg = Registry::new(vec![&CARD, &DP3000, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-009"]));
        g.players[0].battle.push(inst(2, &["T-RTAMER"])); // red Tamer
        g.players[1].battle.push(inst(10, &["T-3K"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "3000 foe deleted with the 4000 cap granted by a red Tamer"
        );
    }
}
