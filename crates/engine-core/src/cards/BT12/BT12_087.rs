//! BT12-087 Taiki Kudo.
//! tamer; red; play cost 3; level none; DP none.
//! Traits: Hunter, Xros Heart.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Main Phase] By placing 1 of your Digimon cards with ＜Save＞ in its text from your hand under this Tamer, ＜Draw 1＞. (Draw 1 card from your deck.)[Your Turn] When one of your Digimon would digivolve into a Digimon card with ＜Save＞ in its text, by suspending this Tamer and placing 1 card from under one of your Tamers as the bottom digivolution card of that Digimon, reduce the digivolution cost by 1.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_087::REDUCE_GATE;
use crate::decision::prompt::catalog::bt12_087::REDUCE_PICK;
use crate::decision::prompt::catalog::bt12_087::STORE_GATE;
use crate::decision::prompt::catalog::bt12_087::STORE_PICK;

// [Start of Your Main Phase]: §15-7 "by placing 1 ＜Save＞-text Digimon from hand under this Tamer"
// → labeled yes/no gate, then a mandatory pick → place + ＜Draw 1＞. Skipped with no qualifier.
static START_MAIN_PLACE_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&STORE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(|d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::bt12_087::SAVE_TEXT.matches(&d)
        }),
        card_prompt: &STORE_PICK,
        host: CostPlacementHost::This,
        cards: CostTamerCards::FaceUp(CostCardSources::Hand),
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
    }),
});

static SAVE_REDUCER: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    stages: &EffectStage::If {
        condition: |ctx, _| {
            common::tamer_digivolve_placement_available(ctx, |card| {
                common::save_digimon(&card, &crate::card_query::catalog::bt12_087::SAVE_TEXT)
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
    number: "BT12-087",
    name: "工藤タイキ",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::HUNTER, crate::TypeTrait::XROS_HEART],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By placing 1 of your Digimon cards with ＜Save＞ in its text from your hand under this Tamer, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のメインフェイズ開始時】自分の手札から、≪セーブ≫の記述があるデジモンカード1枚をこのテイマーの下に置くことで、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方主要階段開始時】從我方手牌中，將1張有記載《儲存》的數碼寶貝卡放置在此馴獸師下面，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的主要阶段开始时】可从我方的手牌中，将1张记述有《保存》的数码宝贝卡牌置于此驯兽师的下方，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_MAIN_PLACE_DRAW_STAGES,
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

    static SAVE_DIGIMON: CardDef = CardDef {
        number: "T-SAVE",
        name: "Savemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: place a ＜Save＞-text Digimon from hand under this Tamer → draw 1.
    #[test]
    fn start_main_places_save_digimon_and_draws() {
        let reg = Registry::new(vec![&CARD, &SAVE_DIGIMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-087"]));
        g.players[0].hand = vec!["T-SAVE".into(), "T-PLN".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into()];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let i = options
                        .iter()
                        .position(|c| c == "T-SAVE")
                        .expect("save present");
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-SAVE"),
            "the ＜Save＞ Digimon placed under the Tamer"
        );
        // placed 1 (-1) + drew 1 (+1) → hand size unchanged (the non-qualifier stayed).
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "placed 1 then drew 1 (net 0)"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-SAVE"),
            "the placed card left the hand"
        );
    }

    // [Your Turn] reducer: digivolving into a ＜Save＞-text card is reduced by 1 (suspend + place).
    #[test]
    fn save_reducer_cuts_digivolve_cost() {
        static SRC: CardDef = CardDef {
            number: "T-SRC",
            name: "Srcmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SAVE_TGT: CardDef = CardDef {
            number: "T-STGT",
            name: "Savetgt",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            prints_save: true,
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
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
            colors: &[Color::Red],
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
            .push(on_field(5, &["T-UND", "BT12-087"])); // Tamer w/ 1 under-card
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
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-PLN"]));
        g.players[0].security = vec!["BT12-087".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT12-087")),
            "the Tamer played from security for free"
        );
    }
}
