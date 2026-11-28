//! BT15-072 Vilemon（イビルモン） — Digimon / Purple / Lv.4 / DP 4000 / play 4 / digivolve Purple 2 from Lv.3
//!   / Champion / Virus / [Evil].
//! Effect: ＜Blocker＞
//!         [All Turns] When one of your [Apocalymon] or Digimon with the [Dark Masters] trait would
//!           leave the battle area other than by one of your effects, by deleting this Digimon,
//!           prevent 1 of those Digimon from leaving.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q2560.

use crate::card_query::catalog::bt15_072 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_072::PREVENT_GATE;

static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (m.by_player != Some(ctx.controller))
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && (d.is_digimon
                                && (d.matches_name(&query::NAME_EXACT_1)
                                    || d.matches_trait(&query::TRAIT_EXACT_DARK_MASTERS)))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, input| {
            common::prevent_one_leave(ctx, input.captured())
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT15-072",
    name: "イビルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::EVIL],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When one of your [Apocalymon] or Digimon with the [Dark Masters] trait would leave the battle area other than by one of your effects, by deleting this Digimon, prevent 1 of those Digimon from leaving.",
            "【お互いのターン】自分の「アポカリモン」か特徴に「ダークマスターズ」を持つ自分のデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンを消滅させることで、そのデジモン1体は離れない。",
            "【雙方回合】我方的「啟示錄獸」或我方擁有「黑暗四天王」特徵的數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅此數碼寶貝，其中1隻數碼寶貝即不會離開。",
            "【双方的回合】当我方的“启示录兽”或我方拥有“黑暗四天王”特征的数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭此数码宝贝，并使那其中的1只数码宝贝不会离开。",
        ),
    }],
    effects: &[Effect::staged(
        When::WouldLeaveBoard,
        StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &PREVENT_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dark Masters]-trait Digimon (the protected pool member).
    static DARK_MASTER: CardDef = CardDef {
        number: "T-DM",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };
    // A NON-protected Digimon (no [Dark Masters], not [Apocalymon]).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An OPPONENT Option that returns the controller's [Dark Masters] to its owner's hand (a non-
    // your-effect leave → the prevent window opens). Returns iid 5.
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncermon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(5),
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT15-072"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // The opponent bounces the controller's [Dark Masters] → Vilemon pays (deletes itself) and the
    // [Dark Masters] does NOT leave the battle area (Q2560: a bounce IS a "leave").
    #[test]
    fn prevents_bounce_of_dark_masters_by_deleting_self() {
        let reg = Registry::new(vec![&CARD, &DARK_MASTER, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent (p1) acts on their turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-072"])); // p0's Vilemon (cost material)
        g.players[0].battle.push(inst(5, &["T-DM"])); // p0's [Dark Masters] (protected)
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay: delete Vilemon to prevent
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "the [Dark Masters] did NOT leave"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Vilemon was deleted as the cost"
        );
    }

    // Declining the gate → the [Dark Masters] leaves (bounced to hand), Vilemon survives.
    #[test]
    fn declining_lets_it_leave() {
        let reg = Registry::new(vec![&CARD, &DARK_MASTER, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-072"]));
        g.players[0].battle.push(inst(5, &["T-DM"]));
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the [Dark Masters] left (bounced)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DM"),
            "it went back to hand"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Vilemon survives (declined)"
        );
    }

    // A NON-protected Digimon (no [Dark Masters], not [Apocalymon]) leaving → no offer, it leaves.
    #[test]
    fn does_not_protect_a_plain_digimon() {
        // Bouncer that returns iid 5 (now a plain Digimon).
        let reg = Registry::new(vec![&CARD, &PLAIN, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-072"]));
        g.players[0].battle.push(inst(5, &["T-PLN"])); // NOT protected
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut any_gate = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !any_gate,
            "no prevent offer for a non-[Dark Masters]/[Apocalymon] leaver"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the plain Digimon left"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Vilemon untouched"
        );
    }

    // §15-7-2 (Q5599): Vilemon itself is the cost, and here it can't be deleted by effects —
    // so the cost goes unpaid and the [Dark Masters] is bounced after all.
    #[test]
    fn an_undeletable_vilemon_lets_the_dark_masters_leave() {
        let reg = Registry::new(vec![&CARD, &DARK_MASTER, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        let mut sac = inst(1, &["BT15-072"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[0].battle.push(inst(5, &["T-DM"]));
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // opt into the prevent — the cost still cannot be paid
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the immune Vilemon survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "§15-7-2: an unpaid cost buys no prevention — the [Dark Masters] left"
        );
    }
}
