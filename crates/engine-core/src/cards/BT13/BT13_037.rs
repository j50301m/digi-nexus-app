//! BT13-037 Liamon（ライアモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion, Vaccine, [Holy Beast].
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [When Attacking] By trashing the top card of your security stack, 1 of your opponent's
//!         Digimon gets -4000 DP for the turn.
//! Inherited: [When Attacking][Once per Turn] If there're 6 or fewer total cards in both players'
//!            security stacks, 1 of your opponent's Digimon gets -4000 DP for the turn.
//!            (the BT13 Kudamon-line shared box: -2000 DP)
//! Security: (none)
//!
//! - `[When Attacking]` §15-7 optional cost "by trashing the top card of your security stack": a
//!   labeled yes/no gate, then the §15-7-2 benefit -4000 DP to 1 chosen opponent Digimon. The trash
//!   is paid via `Op::TrashSecurityTop{n:1}`. §15-7-5: only the cost decides whether to offer —
//!   an opponent with no Digimon to debuff still gets asked, and the security card is really trashed.
//! - inherited `[When Attacking][Once per Turn]`: the BT13 Kudamon-line shared box (= BT13-034).

use crate::cards::card_bt13_034::kudamon_inherited_minus2000;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_037::COST_GATE;
use crate::decision::prompt::catalog::bt13_037::TARGET_PICK;

const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.security_len(ctx.controller) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2: the target is chosen only once the cost was actually paid.
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: target,
                delta: -4000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-037",
    name: "ライアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once per Turn] If there're 6 or fewer total cards in both players' security stacks, 1 of your opponent’s Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]お互いのセキュリティ合計が6枚以下なら、このターンの間、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］若雙方安全區卡片合計6張以下，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]若双方的安防卡牌合计不多于6张，则本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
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
                "[When Attacking] By trashing the top card of your security stack, 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】自分のセキュリティを上から1枚破棄することで、このターンの間、相手のデジモン1体をDP-4000。",
                "【攻擊時】從我方安全區最上面廢除1張卡片，在這個回合，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】可丢弃我方安防区最上方的1张卡牌，本回合中，对方1只数码宝贝的DP-4000。",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| kudamon_inherited_minus2000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    // High base DP so that after the -4000 debuff the defender still survives the battle vs the
    // 4000-DP attacker (Liamon) — otherwise the defender is deleted and `effective_dp` reads 0.
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: pay (trash top security) → -4000 DP to an opponent Digimon.
    #[test]
    fn when_attacking_pays_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-037"]));
        let mut opp = inst(9, &["T-OPP"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            7000,
            "-4000 from 11000"
        );
        assert_eq!(
            e.committed().players[0].security.len(),
            1,
            "top security trashed"
        );
    }

    // Decline the cost → nothing happens (security intact, DP unchanged).
    #[test]
    fn when_attacking_decline() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-037"]));
        let mut opp = inst(9, &["T-OPP"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        g.players[0].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            11000,
            "unchanged"
        );
        assert_eq!(
            e.committed().players[0].security.len(),
            1,
            "security intact"
        );
    }

    // §15-7-5: the cost (trash the top security card) is payable, so the gate is offered even with
    // no opponent Digimon to debuff. Answering yes really trashes the card and emits no §15-7-2 line.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        // An Option with no [Security] box: the §13 check just trashes it — no battle.
        static SEC_OPT: CardDef = CardDef {
            number: "T-SECOPT",
            name: "Secopt",
            card_type: CardType::Option,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-037"]));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-SECOPT".into()]; // opponent controls no Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
            "the security-trash cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].security.len(),
            1,
            "the security card really was trashed"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // Inherited [When Attacking][Once Per Turn] (box #1, the shared BT13-034 Kudamon-line box):
    // total security ≤6, Liamon buried under a top card → -2000 DP.
    #[test]
    fn inherited_minus2000_when_six_or_fewer_security() {
        static TOP37: CardDef = CardDef {
            number: "T-TOP37",
            name: "T-TOP37",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP37, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-037", "T-TOP37"]));
        let mut opp = inst(9, &["T-OPP"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()]; // total 4 ≤ 6
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(9),
            },
            &[Answer::Iids(vec![9])],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            9000,
            "-2000 from 11000"
        );
    }
}
