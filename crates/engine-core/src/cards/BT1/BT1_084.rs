//! BT1-084 Omnimon（オメガモン） — White Lv.7 Digimon, DP 15000, play cost 15, [Holy Warrior][Royal Knight], Vaccine.
//! Digivolve: Red or Blue Lv.6: Cost 6.
//! Effect: [When Digivolving] Choose 1 of your opponent's Digimon. Delete all of your
//!         opponent's Digimon that share a name with it.
//!         [When Attacking] You can unsuspend this Digimon by returning 1 of this Digimon's
//!         level 6 digivolution cards to your hand.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q939 — digivolve from one red or blue Lv.6 Digimon by paying the cost.
//!
//! References: §2-3-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_084::CHOOSE_PROMPT;
use crate::decision::prompt::catalog::bt1_084::RETURN_PICK;
use crate::decision::prompt::catalog::bt1_084::UNSUSPEND_GATE;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(chosen) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &CHOOSE_PROMPT)?
    else {
        return Ok(Outcome::Nothing);
    };
    // §2-3-1 / Q3237 shape: "share a name with it" is the board's own same-name question —
    // the chosen top's CURRENT names (a §15-12-2 rename replaces the whole identity) against
    // each candidate's, compared as name IDENTITIES so 完全同一名称 does not merge the two
    // 「ハックモン」 (the official example for this very card).
    let targets: Vec<Op> = Simultaneous::Delete {
        targets: ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| ctx.game.shares_name(ctx.registry, &chosen, iid))
            .collect(),
    }
    .into_ops();
    Ok(Outcome::Sequence(targets))
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&UNSUSPEND_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| d.printed_level().equal_to(6),
        prompt: &RETURN_PICK,
        to_deck_bottom: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT1-084",
    name: "オメガモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    // Q939: the cost-area colour list permits either single source.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Choose 1 of your opponent's Digimon. Delete all of your opponent's Digimon that share a name with it.",
                "【進化時】相手のデジモン1体を選ぶ。そのデジモンと同じ名称の相手のデジモン全てを消滅させる。",
                "【進化時】選擇1隻對方的數碼寶貝。消滅對方全數與該數碼寶貝同名稱的數碼寶貝。",
                "【进化时】选择对方的1只数码宝贝，消灭对方所有与被选中的数码宝贝名称相同的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You can unsuspend this Digimon by returning 1 of this Digimon's level 6 digivolution cards to your hand.",
                "【アタック時】このデジモンの進化元のLv.6のデジモンカード1枚を手札に戻すことで、このデジモンをアクティブにする。",
                "【攻擊時】將此數碼寶貝的1張Lv.6進化元卡放回手牌，此數碼寶貝置為活動狀態。",
                "【攻击时】可将此数码宝贝的进化源中1张Lv.6的数码宝贝卡牌放回到手牌中，将此数码宝贝转换为活跃状态。",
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
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED6: CardDef = CardDef {
        number: "T-RED6",
        name: "Redmega",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BLU6: CardDef = CardDef {
        number: "T-BLU6",
        name: "Bluemega",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static AGU: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Q939: either single-colour source qualifies.
    #[test]
    fn normal_digivolve_from_a_mono_colour_lv6_source_now_qualifies() {
        let reg = Registry::new(vec![&CARD, &RED6, &BLU6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-RED6"], false));
        g.players[0].battle.push(inst(2, &["T-BLU6"], false));
        g.players[0].hand = vec!["BT1-084".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "a mono-red Lv.6 source qualifies via the normal digivolve line (Q939, OR)"
        );
        assert!(
            sim.can_digivolve(0, 0, 2),
            "a mono-blue Lv.6 source qualifies via the normal digivolve line (Q939, OR)"
        );
    }

    #[test]
    fn printed_red_or_blue_circle_does_not_authorize_dna() {
        let reg = Registry::new(vec![&CARD, &RED6, &BLU6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-RED6"], false));
        g.players[0].battle.push(inst(2, &["T-BLU6"], false));
        g.players[0].hand = vec!["BT1-084".into()];
        let actions = crate::legal_actions(&g, &reg).expect("board query settles");
        for target in [1, 2] {
            assert!(actions.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target
            }));
        }
        assert!(
            !actions
                .iter()
                .any(|action| matches!(action, Action::DnaDigivolve { .. }))
        );
    }

    // [When Digivolving]: choosing an Agumon deletes BOTH Agumon (shared name),
    // leaving the differently-named Digimon.
    #[test]
    fn digivolve_deletes_all_sharing_chosen_name() {
        let reg = Registry::new(vec![&CARD, &RED6, &BLU6, &AGU, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6; // afford the digivolution cost
        g.players[0].battle.push(inst(1, &["T-RED6"], false)); // Red Lv6 source
        g.players[0].battle.push(inst(2, &["T-BLU6"], false)); // Blue Lv6 source
        g.players[0].hand = vec!["BT1-084".into()];
        g.players[1].battle.push(inst(10, &["T-AGU"], false));
        g.players[1].battle.push(inst(11, &["T-AGU"], false));
        g.players[1].battle.push(inst(12, &["T-OTH"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Choose one of the Agumon (iid 10).
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        let opp_names: Vec<&str> = c.players[1]
            .battle
            .iter()
            .filter_map(|i| i.stack_top())
            .map(|s| s.as_str())
            .collect();
        assert_eq!(
            opp_names,
            vec!["T-OTH"],
            "both Agumon deleted, Othermon survives"
        );
    }

    // [When Attacking] returns a Lv.6 digivolution card to hand and unsuspends. (Revert the
    // ReturnDigivolutionCardToHand op → the under-card stays and the hand is empty.)
    #[test]
    fn attacking_returns_level6_digivolution_card_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &RED6, &BLU6, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Omnimon with two Lv.6 digivolution cards.
        g.players[0]
            .battle
            .push(inst(1, &["T-RED6", "T-BLU6", "BT1-084"], false));
        g.players[1].battle.push(inst(2, &["T-OTH"], true)); // suspended → legal target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        // pay the cost
        // Two Lv.6 candidates (T-RED6 at idx 0, T-BLU6 at idx 1) — return the first.
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle[0].suspended, "unsuspended");
        assert_eq!(
            c.players[0].battle[0].stack().len(),
            2,
            "one Lv.6 source returned"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RED6"),
            "the returned Lv.6 card is in hand"
        );
    }
}
