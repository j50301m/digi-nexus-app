//! BT23-026 Lopmon（ロップモン） — Digimon / Yellow·Green / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Beast][CS].
//! Digivolve: Yellow·Green Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Kokomon]/Lv.2 w/[CS] trait: Cost 0.
//! [Effect]
//!   [Your Turn] While you have [Makiko Date], this Digimon can digivolve into [Antylamon] in the
//!     hand for a digivolution cost of 3, ignoring digivolution requirements.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any of your other Digimon suspend, 1 of your opponent's
//!     Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: Q5255 — official answer unpublished (empty); simultaneous activation with another
//!   digivolve-granting effect follows the general §15-6 simultaneous-trigger self-ordering.
//!
//! References: §2-3-1-2.

use crate::card_query::catalog::bt23_026 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_026::DP_PICK;

/// O1 grant condition: "While you have [Makiko Date]" — a field card named Makiko Date.
fn has_makiko_date(ctx: &PersistentCtx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.matches_name(&query::PRINTED_1)
    })
}

/// Inherited `[All Turns][OPT]`: one of your OTHER Digimon suspends → 1 opponent Digimon -2000 DP.
fn other_suspends_debuff(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_digimon
            && Some(m.iid.clone()) != ctx.self_iid.clone()
    }) {
        return Ok(Outcome::Nothing);
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing); // no target
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-026",
    name: "ロップモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Kokomon]/Lv.2 w/[CS] trait: Cost 0 (two lines).
        DigivolveReq {
            cost: 0,
            name_exact: Some("チョコモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::CS],
    digivolve_grants: &[DigivolveGrant {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        into_name: "アンティラモン",
        into_pred: None,
        cost: 3,
        condition: has_makiko_date,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When any of your other Digimon suspend, 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【お互いのターン】[ターンに1回]他の自分のデジモンがレストしたとき、ターン終了まで、相手のデジモン1体をDP-2000。",
            "【雙方回合】［每回合1次］我方其他數碼寶貝休息時，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
            "【双方的回合】[每回合1次]当我方的其它数码宝贝转换为休息状态时，直到回合结束为止，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| other_suspends_debuff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An "Antylamon" stub whose printed line a Lv.3 Lopmon can NEVER satisfy — only the O1 grant
    // enables the digivolution.
    static ANTYLAMON: CardDef = CardDef {
        number: "T-ANT",
        name: "アンティラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static MAKIKO: CardDef = CardDef {
        number: "T-MAK",
        name: "伊達真希子",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("チョコモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(2) && r.cost == 0)
        );
    }

    // With [Makiko Date] on your turn: Lopmon digivolves into a hand Antylamon for cost 3,
    // ignoring its requirements.
    #[test]
    fn grant_digivolves_into_antylamon_with_makiko() {
        let reg = Registry::new(vec![&CARD, &ANTYLAMON, &MAKIKO, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-026"]));
        g.players[0].battle.push(inst(2, &["T-MAK"]));
        g.players[0].hand = vec!["T-ANT".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let lopmon = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("instance");
        assert_eq!(
            lopmon.stack(),
            vec!["BT23-026", "T-ANT"],
            "Antylamon stacked on"
        );
        assert_eq!(
            c.memory, 2,
            "the grant's digivolution cost of 3 was paid (5 -> 2)"
        );
    }

    // Without [Makiko Date] the grant is inactive and the printed Lv.4 line can't apply.
    #[test]
    fn no_grant_without_makiko() {
        let reg = Registry::new(vec![&CARD, &ANTYLAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-026"]));
        g.players[0].hand = vec!["T-ANT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["BT23-026"],
            "unchanged"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-ANT".to_string()],
            "Antylamon still in hand"
        );
    }

    // Inherited: another of your Digimon suspending (attack declaration) → 1 opponent -2000 DP.
    #[test]
    fn inherited_other_suspend_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &ATTACKER, &OPP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-026", "T-CARR"])); // Lopmon buried (inherited live)
        g.players[0].battle.push(inst(2, &["T-ATK"])); // the OTHER Digimon that will suspend
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 4000 DP
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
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
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "-2000 DP applied for the turn"
        );
    }

    // The CARRIER (Lopmon's own stack) suspending is NOT "another of your Digimon".
    #[test]
    fn inherited_does_not_fire_on_own_carrier_suspend() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-026", "T-CARR"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-SEC".into()];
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
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            4000,
            "no debuff from the carrier's own suspend"
        );
    }
}
