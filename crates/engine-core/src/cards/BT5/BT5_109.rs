//! BT5-109 Mega Digimon Fusion!（究極合体デジモンへの融合！） — White Option, play cost 0.
//! Effect: [Main] The next time one of your Digimon digivolves from level 6 to level 7 this turn,
//!           reduce the memory cost of the digivolution by 6. At the end of the turn, return the
//!           Digimon that digivolved with this effect to the bottom of its owner's deck. Trash all of
//!           the digivolution cards of that Digimon.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - effect[0] `[Main]` (M9 + G): register the one-shot conditional digivolve discount — the next
//!   Lv.6→Lv.7 digivolve this turn costs 6 less (`Op::SetNextDigivolveDiscountConditional { cond:
//!   DigivolveDiscountCond { from_level: 6, to_level: 7, delta: 6, return_at_eot: true } }`). The
//!   `return_at_eot: true` flag makes the engine TAG the digivolved-into instance when the discount
//!   is consumed and, at the genuine turn handover, return that instance to its owner's deck bottom
//!   (§4-7-8 auto-trashes its digivolution cards) — the whole deferred-EOT-return is automatic from
//!   the flag (M9). Q1383: the discount applies even when an EFFECT does the Lv.6→Lv.7 digivolve (G
//!   lives in `Reader::digivolve_costs`, shared by action and op digivolves).
//! - effect[1] `[Security]`: add this card to its owner's hand (`Op::ReturnThisSecurityCard`).

use crate::cards::prelude::*;

fn main_body(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::SetNextDigivolveDiscountConditional {
            player: ctx.controller,
            cond: DigivolveDiscountCond {
                color: None,
                from_level: Some(6),
                to_level: Some(7),
                to_traits: Vec::new(),
                delta: 6,
                return_at_eot: true,
            },
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-109",
    name: "究極合体デジモンへの融合！",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(0),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] The next time one of your Digimon digivolves from level 6 to level 7 this turn, reduce the memory cost of the digivolution by 6. At the end of the turn, return the Digimon that digivolved with this effect to the bottom of its owner's deck. Trash all of the digivolution cards of that Digimon.",
                "【メイン】このターンの間、次に自分のデジモンがLv.6からLv.7に進化するときに支払う進化コストを-6する。このターン終了時、この効果で進化した自分のデジモンをデッキの下に戻す。そのデジモンの持つ進化元は破棄する。",
                "【主要】此回合內，要將我方數碼寶貝從Lv.6進化到Lv.7時耗費進化消耗值-6。此回合結束時，將以此效果進化的我方數碼寶貝放回卡組下面。廢除該數碼寶貝所持有的進化元。",
                "【主要】本回合中，当下次我方的数码宝贝将要从Lv.6进化至Lv.7时需支付的进化费用-6。当本回合结束时，将我方通过此效果进化的数码宝贝放回到卡组最下方。丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static LV7: CardDef = CardDef {
        number: "T-L7",
        name: "Sevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(6),
            cost: 8,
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

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn drive(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
        while r == StepResult::AwaitDecision {
            let kind = e.decision().map(|d| d.kind.selection_kind().clone());
            r = match kind {
                Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(false)),
                Some(DecisionKind::ChooseMode { .. }) => e.answer_choice(Answer::Number(0)),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        r
    }

    // box1 (M9): the Lv.6→Lv.7 digivolve is discounted by 6, and the resulting Digimon returns to
    // the deck bottom at end of turn.
    #[test]
    fn discount_then_return_at_eot() {
        let reg = Registry::new(vec![&CARD, &LV6, &LV7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(on_field(1, "T-L6")); // the Lv.6 source
        g.players[0].hand = vec!["BT5-109".into(), "T-L7".into()];
        g.players[0].deck = vec!["D0".into(), "D1".into(), "D2".into()]; // for draws/handover
        g.players[1].deck = vec!["E0".into(), "E1".into(), "E2".into()];
        let mut e = Engine::new(g, &reg);
        // Use the Option (cost 0) → registers the conditional discount.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let mem_before = e.committed().memory;
        // Digivolve L6 → L7 (printed cost 8) → discounted by 6 → pay 2.
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = drive(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        {
            let c = e.committed();
            assert_eq!(c.memory, mem_before - 2, "cost 8 − 6 discount = 2");
            assert!(
                c.players[0].battle.iter().any(|i| i.iid == 1),
                "the Lv.7 is on the field"
            );
            assert_eq!(
                c.pending_eot_returns
                    .iter()
                    .map(|pending| pending.iid)
                    .collect::<Vec<_>>(),
                vec![1],
                "the digivolved instance is queued for EOT return"
            );
        }
        // Pass to the genuine turn handover → the instance returns to the deck bottom.
        let r = e.act(Action::Pass);
        let r = drive(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "returned to deck at end of turn"
        );
        assert!(
            c.pending_eot_returns.is_empty(),
            "the return queue is drained"
        );
    }

    // box #1 [Security]: a checked Option card is added to its owner's hand (not trashed).
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(on_field(1, "T-L6"));
        g.players[1].security = vec!["BT5-109".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let r = drive(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT5-109"));
        assert!(!c.players[1].trash.iter().any(|x| x == "BT5-109"));
    }
}
