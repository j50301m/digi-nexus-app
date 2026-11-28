//! BT12-096 Tagiru Akashi.
//! tamer; purple; play cost 4; level none; DP none.
//! Traits: Hunter.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Turn] If you have 2 memory or less, set your memory to 3.[Your Turn] When one of your Digimon would digivolve into a Digimon card with ＜Save＞ in its text, by suspending this Tamer and placing 1 card from under one of your Tamers as the bottom digivolution card of that Digimon, reduce the digivolution cost by 1.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_096::REDUCE_GATE;
use crate::decision::prompt::catalog::bt12_096::REDUCE_PICK;

fn start_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

static SAVE_REDUCER: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    stages: &EffectStage::If {
        condition: |ctx, _| {
            common::tamer_digivolve_placement_available(ctx, |card| {
                common::save_digimon(&card, &crate::card_query::catalog::bt12_096::SAVE_TEXT)
            })
        },
        then: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&REDUCE_GATE),
            payment: CostPlan::InOrder(IndependentCosts::new(
                CostStep::suspend_self(),
                CostStep::material(common::tamer_digivolve_placement_payment(&REDUCE_PICK)),
            )),
            benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(1)),
        }),
    },
};

pub static CARD: CardDef = CardDef {
    number: "BT12-096",
    name: "明石タギル",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::HUNTER],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon would digivolve into a Digimon card with ＜Save＞ in its text, by suspending this Tamer and placing 1 card from under one of your Tamers as the bottom digivolution card of that Digimon, reduce the digivolution cost by 1.",
                "【自分のターン】自分のデジモンが≪セーブ≫の記述があるデジモンカードに進化するとき、このテイマーをレストさせ、自分のテイマーの下のカード1枚をそのデジモンの進化元の下に置くことで、支払う進化コスト-1。",
                "【我方回合】我方數碼寶貝進化成有記載《儲存》的數碼寶貝卡時，使此馴獸師休息，將我方馴獸師下面的1張卡片放置在該數碼寶貝的進化元下面，耗費進化消耗值-1。",
                "【我方的回合】当我方数码宝贝将要进化成记述有《保存》的数码宝贝卡牌时，可将此驯兽师转换为休息状态，然后将我方驯兽师下方的1张卡牌置于该数码宝贝的进化源最下方，并使需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_turn_set_memory(ctx),
            },
        ),
        Effect::staged(When::WouldDigivolve, SAVE_REDUCER),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: with 2 memory or less, set memory to 3.
    #[test]
    fn start_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-096"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "memory set to 3 at start of your turn"
        );
    }

    // effect[1] [Your Turn] reducer: digivolving into a ＜Save＞-text card is reduced by 1 (suspend +
    // place 1 under-Tamer card as the bottom digivolution card).
    #[test]
    fn save_reducer_cuts_digivolve_cost() {
        static SRC: CardDef = CardDef {
            number: "T-SRC",
            name: "Srcmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SAVE_TGT: CardDef = CardDef {
            number: "T-STGT",
            name: "Savetgt",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            prints_save: true,
            digivolve: &[DigivolveReq {
                colors: &[Color::Purple],
                level: Some(3),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static UNDER: CardDef = CardDef {
            number: "T-UND",
            name: "Underfill",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(2),
            dp: CardNumber::new(2000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &SAVE_TGT, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["T-SRC"])); // the digivolving source
        g.players[0]
            .battle
            .push(on_field(5, &["T-UND", "BT12-096"])); // Tamer w/ 1 under-card
        g.players[0].hand = vec!["T-STGT".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let answer = crate::card_test_choices::first_complete_selection(
                &e.decision().expect("discount selection").kind,
            );
            r = e.answer_choice(answer); // accept the discount gate
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "cost 3 − 1 = 2 paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "the Tamer was suspended as the cost"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-FILL"]));
        g.players[0].security = vec!["BT12-096".into()];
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
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-096")),
            "the Tamer played from security for free"
        );
    }
}
