//! BT22-014 Gaiomon（ガイオウモン） — Digimon / Red·Black / Lv.6 / DP 13000 / play 13 / Mega / Virus /
//!   [Dragonkin]/[X Antibody]/[CS].
//! Digivolve: Red/Black Lv.5: Cost 5 (§4-24 two single-colour OR lines, NEVER `colors:&[Red,Black]`).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Greymon] in name or w/[CS] trait: Cost 4.
//! [Effect]
//!   ＜Raid＞ ＜Reboot＞
//!   [When Digivolving] You may unsuspend 1 of your opponent's Digimon. Then, this Digimon may attack.
//!   [All Turns] [Once Per Turn] When attack targets change, this Digimon gains ＜Piercing＞ and +5000 DP
//!     for the turn.
//!   (Rule) Name: Also treated as having [Greymon].
//! [Inherited] (none)
//! [Security] (none)
//!
//! - [X Antibody] canonical trait spelling is HYPHENATED "X-Antibody" (the card NAME has a space).
//!
//! - digivolve: "Red/Black Lv.5 cost 5" = TWO single-colour OR lines (§4-24); "Lv.5 w/[Greymon] in
//!   name OR w/[CS] trait" = a `name: Some("グレイモン")` Lv.5 line PLUS a colourless `level: 5`
//!   `traits: ["CS"]` line, both cost 4.
//!
//! References: §11, §16-16, §2-3-4-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_014::UNSUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // "You may unsuspend 1 of your opponent's Digimon." — labeled gate then pick.
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if !opps.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(opps, 0, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Unsuspend { iid });
    }
    // "Then, this Digimon may attack." — optional, turn-end-gate-waived.
    ops.push(Op::EndOfTurnAttack {
        attacker: me,
        suspend: true,
    });
    Ok(Outcome::Sequence(ops))
}

/// `[All Turns][Once Per Turn]` `When::TargetSwitched`: on ANY attack-target switch, this Digimon gains
/// ＜Piercing＞ and +5000 DP for the turn.
fn on_target_switched(ctx: &Ctx) -> RunResult {
    let Event::TargetSwitched { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        },
        Op::ModifyDp {
            iid: me,
            delta: 5000,
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-014",
    name: "ガイオウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 4,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::CS,
    ],
    also_having: &["グレイモン"],
    properties: &[Property::Raid, Property::Reboot],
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
                "[When Digivolving] You may unsuspend 1 of your opponent's Digimon. Then, this Digimon may attack.",
                "【進化時】相手のデジモン1体をアクティブにできる。その後、このデジモンでアタックできる。",
                "【進化時】對方1隻數碼寶貝可置為活動狀態。之後，可以使用此數碼寶貝進行攻擊。",
                "【进化时】可以将对方的1只数码宝贝转换为活跃状态。此后，可以用此数码宝贝进行攻击。",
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
                "[All Turns] [Once Per Turn] When attack targets change, this Digimon gains ＜Piercing＞ and +5000 DP for the turn.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、ターン終了まで、このデジモンは≪貫通≫を得て、DP+5000。",
                "【雙方回合】［每回合1次］攻擊對象變更時，在回合結束前，此數碼寶貝獲得《貫通》、DP值+5000。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，直到回合结束为止，此数码宝贝获得《贯通》效果，且DP+5000。",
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
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_target_switched(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Red Lv.5 source (matches ONLY the Red Lv.5 cost-5 line → no cost-line ChooseMode).
    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FRIEND_ATK: CardDef = CardDef {
        number: "T-FA",
        name: "FriendAtk",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: unsuspend a suspended opponent Digimon; decline the follow-up attack.
    #[test]
    fn when_digivolving_unsuspends_opponent() {
        let reg = Registry::new(vec![&CARD, &RED5, &FRIEND_ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R5"], false)); // the Red Lv.5 source
        g.players[0].hand = vec!["BT22-014".into()];
        g.players[0].deck = vec!["T-R5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FA"], true)); // a SUSPENDED opponent Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // unsuspend gate: yes
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // decline the attack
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
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "the opponent Digimon was unsuspended"
        );
    }

    // [All Turns][OPT]: a friendly attacker's target is switched (a block) → Gaiomon gains ＜Piercing＞
    // and +5000 DP for the turn (fires on ANY switch, BT12-070 idiom).
    #[test]
    fn target_switch_grants_piercing_and_dp() {
        let reg = Registry::new(vec![&CARD, &FRIEND_ATK, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-014"], false)); // Gaiomon (the observer)
        g.players[0].battle.push(inst(2, &["T-FA"], false)); // a friendly attacker to be blocked
        g.players[1].battle.push(inst(10, &["T-BLK"], false)); // the blocker (opponent)
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // block → target switch
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "Gaiomon gained ＜Piercing＞ on the switch"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            13000 + 5000,
            "Gaiomon got +5000 DP for the turn"
        );
    }
}
