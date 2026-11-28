//! BT5-110 All Delete（オールデリート） — White Option, play cost 10.
//! Effect: [Main] You may return 1 of your Digimon with [Omnimon] in its name to its owner's hand to
//!           delete all Digimon and Tamers. Trash all of the digivolution cards of the Digimon you
//!           returned with this effect.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! References: Q1384, §4-7-8.

use crate::card_query::catalog::bt5_110 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_110::RETURN_GATE;
use crate::decision::prompt::catalog::bt5_110::RETURN_PICK;

// An any-side Tamer filter.
fn any_tamer() -> Filter {
    Filter::any_digimon().card_type(Some(CardType::Tamer))
}

const MAIN_BODY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnFieldToHand {
        candidates: |ctx| {
            // The cost requires one of YOUR Omnimon-named Digimon.
            let cands: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    top_card_def(ctx.game, ctx.registry, iid)
                        .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_OMNIMON))
                })
                .collect();
            if cands.is_empty() {
                return Vec::new();
            }
            cands
        },
        prompt: &RETURN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // Q1384: ALL Digimon and Tamers, both sides — read on the board the return left.
        let mut targets = ctx.all_digimons(Filter::any_digimon());
        targets.extend(ctx.all_digimons(any_tamer()));
        Ok(ops_or_nothing(Simultaneous::Delete { targets }.into_ops()))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT5-110",
    name: "オールデリート",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(10),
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
                "[Main] You may return 1 of your Digimon with [Omnimon] in its name to its owner's hand to delete all Digimon and Tamers. Trash all of the digivolution cards of the Digimon you returned with this effect.",
                "【メイン】名称に「オメガモン」を含む自分のデジモン1体を手札に戻すことで、デジモンとテイマー全てを消滅させる。この効果で手札に戻したデジモンの持つ進化元は破棄する。",
                "【主要】將我方1隻名稱含有「奧米加獸」的數碼寶貝放回手牌，並消滅全數數碼寶貝和馴獸師。廢除以此效果放回手牌的數碼寶貝所持有的進化元。",
                "【主要】可将我方1只名称中包含“奥米加兽”的数码宝贝放回到手牌中，并消灭所有的数码宝贝和驯兽师。丢弃通过此效果放回到手牌中的数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_BODY_STAGES,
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

    static OMNIMON: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box1 (Q1384): return Omnimon to delete ALL Digimon and Tamers (including your own).
    #[test]
    fn return_omnimon_deletes_all_both_sides() {
        let reg = Registry::new(vec![&CARD, &OMNIMON, &FOE, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        // p0: an Omnimon (over a digivolution card) + a Tamer + another Digimon.
        g.players[0].battle.push(stack_of(1, &["T-FOE", "T-OMNI"]));
        g.players[0].battle.push(on_field(2, "T-FOE"));
        g.players[0].battle.push(on_field(3, "T-TMR"));
        g.players[0].hand = vec!["BT5-110".into()];
        // p1: a Digimon + a Tamer.
        g.players[1].battle.push(on_field(10, "T-FOE"));
        g.players[1].battle.push(on_field(11, "T-TMR"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // return the Omnimon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // The Omnimon returned to hand; its digivolution card (T-FOE) was trashed.
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OMNI"),
            "Omnimon returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FOE"),
            "its digivolution card trashed"
        );
        // EVERY other Digimon and Tamer (both sides) is deleted.
        assert!(
            c.players[0].battle.is_empty(),
            "all of p0's other Digimon/Tamers deleted"
        );
        assert!(
            c.players[1].battle.is_empty(),
            "all of p1's Digimon/Tamers deleted"
        );
    }

    // box #1 [Security]: a checked Option card is added to its owner's hand (not trashed).
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(on_field(1, "T-FOE"));
        g.players[1].security = vec!["BT5-110".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT5-110"));
        assert!(!c.players[1].trash.iter().any(|x| x == "BT5-110"));
    }
}
