//! BT13-044 BanchoLeomon（バンチョーレオモン） — Yellow Digimon / Lv.6 / DP 11000 / play 12 / digivolve Yellow Lv.5 cost 3.
//! Traits: Beastkin · Boss · Form Mega · Attribute Vaccine.
//! [Effect] ＜Blocker＞ [When Digivolving] By trashing the top card of your security stack, 1 of your
//!   opponent's Digimon gets -6000 DP until the end of your opponent's turn. [All Turns][Once Per
//!   Turn] When a card is removed from your security stack, you may play 1 yellow Tamer card from your
//!   hand without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §13-1-6, §15-7-2, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_044::COST_GATE;
use crate::decision::prompt::catalog::bt13_044::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt13_044::TARGET_PICK;

/// A yellow Tamer card.
fn yellow_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Yellow)
}

/// `[When Digivolving]` (§15-7-2): by trashing the top security card, -6000 DP to 1 opp Digimon.
const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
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
                delta: -6000,
                duration: common::until_their_turn_end(ctx),
            }]))
        }),
    }),
};

/// `[All Turns][Once Per Turn]`: when a card leaves your security stack, play 1 yellow Tamer free.
fn on_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack" only
    }
    common::play_one_card_from_zones_gated(ctx, &[Zone::Hand], yellow_tamer, &PLAY_TAMER_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT13-044",
    name: "バンチョーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::BOSS],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When a card is removed from your security stack, you may play 1 yellow Tamer card from your hand without paying the cost.",
                "【お互いのターン】[ターンに1回]自分のセキュリティが減ったとき、自分の手札から、黄のテイマーカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，從我方手牌中，1張黃色馴獸師卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以从我方的手牌中，不支付费用登场1张黄色驯兽师卡牌。",
            ),
        },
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
                "[When Digivolving] By trashing the top card of your security stack, 1 of your opponent's Digimon gets -6000 DP until the end of your opponent's turn.",
                "【進化時】自分のセキュリティを上から1枚破棄することで、次の相手のターン終了まで、相手のデジモン1体をDP-6000。",
                "【進化時】從我方安全區最上面廢除1張卡片，在下一個對方回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【进化时】可丢弃我方安防区最上方的1张卡牌，直到下个对方的回合结束为止，对方1只数码宝贝的DP-6000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "レオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static Y_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "YellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT13-044"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [When Digivolving]: trash top security → 1 opp Digimon -6000; the security removal then also
    // lets the [All Turns] play a yellow Tamer from hand.
    #[test]
    fn when_digivolving_trashes_security_debuffs_and_security_removed_plays_tamer() {
        let reg = Registry::new(vec![&CARD, &LV5, &OPP_D, &Y_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"])); // Leomon source
        g.players[0].hand = vec!["BT13-044".into(), "T-YT".into()];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"])); // opp 11000
        let sec_before = g.players[0].security.len();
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay cost / play Tamer
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the yellow Tamer
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before - 1,
            "top security trashed as cost"
        );
        assert_eq!(crate::effective_dp(c, &reg, 9), 5000, "11000 - 6000");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-YT")),
            "the [All Turns] played a yellow Tamer on the security removal"
        );
    }

    // §15-7-5: only the cost decides whether to ask. With no opponent Digimon to debuff the gate is
    // still offered, the security card is really trashed, and no §15-7-2 "not executed" line appears.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"]));
        g.players[0].hand = vec!["BT13-044".into()];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        // the opponent controls no Digimon at all
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision,
            "the security-trash cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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

    // No security card → the [When Digivolving] cost is unpayable: no debuff.
    #[test]
    fn when_digivolving_noop_without_security() {
        let reg = Registry::new(vec![&CARD, &LV5, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-L5"]));
        g.players[0].hand = vec!["BT13-044".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            11000,
            "no debuff (cost unpayable)"
        );
    }
}
