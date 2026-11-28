//! BT21-088 Tagiru Akashi.
//! tamer; purple, red; play cost 4; level none; DP none.
//! Traits: Hunter, Hero.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Main Phase] By placing 1 Digimon card with ＜Save＞ in its text or the [Hero] trait from your hand under this Tamer, ＜Draw 1＞ and gain 1 memory.[Your Turn] When any of your Digimon would digivolve into a Digimon card with ＜Save＞ in its text or the [Hero] trait, by suspending this Tamer and placing 1 card from under your Tamers as any of their bottom digivolution card, reduce the digivolution cost by 1.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_088::PLACE_GATE;
use crate::decision::prompt::catalog::bt21_088::PLACE_PICK;

use crate::decision::prompt::catalog::bt21_088::REDUCE_GATE;
use crate::decision::prompt::catalog::bt21_088::REDUCE_PICK;

/// "a Digimon card with ＜Save＞ in its text or the [Hero] trait" (the [Start Main] placement target AND
/// the digivolve-INTO reducer predicate).
fn save_or_hero_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_088::SAVE_TEXT.matches(&d)
            || crate::card_query::catalog::bt21_088::TRAIT_EXACT_1.matches(&d))
}

/// effect[1] `[Your Turn]` `When::WouldDigivolve` reducer: by suspending this Tamer and placing 1 card
/// from under your Tamers as the digivolving Digimon's bottom dv-card, reduce the cost by 1.
static SAVE_REDUCER: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    stages: &EffectStage::If {
        condition: |ctx, _| common::tamer_digivolve_placement_available(ctx, save_or_hero_digimon),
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

static START_OF_MAIN_PLACE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Start of YOUR Main Phase]
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
            accept: Some(save_or_hero_digimon),
            card_prompt: &PLACE_PICK,
            host: CostPlacementHost::This,
            cards: CostTamerCards::FaceUp(CostCardSources::Hand),
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![
                Op::Draw { player: p, n: 1 },
                Op::GainMemory {
                    player: p,
                    delta: 1,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-088",
    name: "明石タギル",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Red],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::HUNTER, crate::TypeTrait::HERO],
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
                "[Start of Your Main Phase] By placing 1 Digimon card with ＜Save＞ in its text or the [Hero] trait from your hand under this Tamer, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、≪セーブ≫の記述があるか特徴に「ヒーロー」を持つデジモンカード1枚をこのテイマーの下に置くことで、≪1ドロー≫し、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，將1張有記載《儲存》或擁有「英雄」特徵的數碼寶貝卡放置在此馴獸師下面，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，将1张记述有《保存》或拥有“HERO”特征的数码宝贝卡牌置于此驯兽师的下方，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon would digivolve into a Digimon card with ＜Save＞ in its text or the [Hero] trait, by suspending this Tamer and placing 1 card from under your Tamers as any of their bottom digivolution card, reduce the digivolution cost by 1.",
                "【自分のターン】自分のデジモンが≪セーブ≫の記述があるか特徴に「ヒーロー」を持つデジモンカードに進化するとき、このテイマーをレストさせ、自分のテイマーの下のカード1枚をそのデジモンの進化元の下に置くことで、支払う進化コスト-1。",
                "【我方回合】我方數碼寶貝進化成有記載《儲存》或擁有「英雄」特徵的數碼寶貝卡時，使此馴獸師休息，將我方馴獸師下面的1張卡片放置在該數碼寶貝的進化元下面，耗費進化消耗值-1。",
                "【我方的回合】当我方数码宝贝将要进化成记述有《保存》或拥有“HERO”特征的数码宝贝卡牌时，可将此驯兽师转换为休息状态，然后将我方驯兽师下方的1张卡牌置于该数码宝贝的进化源最下方，并使需支付的进化费用-1。",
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
                stages: &START_OF_MAIN_PLACE_STAGES,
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

    // A ＜Save＞-text Digimon (prints_save via a real box would be needed; here we borrow BT21-011
    // Shoutmon which prints [On Deletion] ＜Save＞). For the hand-placement test we only need a card
    // whose def satisfies `save_or_hero_digimon` — a [Hero]-trait Digimon is the simplest.
    static HERO3: CardDef = CardDef {
        number: "T-HERO3",
        name: "Heromon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HERO],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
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

    // [Start of Your Main Phase]: place a [Hero] Digimon from hand under this Tamer → draw 1 + gain 1.
    #[test]
    fn start_of_main_places_under_and_draws() {
        let reg = Registry::new(vec![&CARD, &HERO3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-088"], false));
        g.players[0].hand = vec!["T-HERO3".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert_eq!(
            tamer.stack(),
            vec!["T-HERO3".to_string(), "BT21-088".to_string()],
            "the [Hero] Digimon is under the Tamer (bottom)"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "spent 1 to place, drew 1 → net unchanged"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PLAIN".to_string()),
            "the drawn card"
        );
        assert_eq!(c.memory, mem_before + 1, "gain 1 memory");
    }

    // REVERT-PROOF: declining the placement gate → no placement, no draw, no memory.
    #[test]
    fn declining_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &HERO3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-088"], false));
        g.players[0].hand = vec!["T-HERO3".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing placed"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-HERO3".to_string()],
            "hand unchanged"
        );
        assert_eq!(c.memory, 2, "no memory gained");
    }

    // effect[1] [Your Turn] WouldDigivolve: digivolving INTO a [Hero] card, by suspending Tagiru + placing
    // 1 under-Tamer card under the digivolving Digimon, the digivolution cost is reduced by 1.
    #[test]
    fn save_or_hero_digivolve_discount_reduces_cost() {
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
        static HERO_TGT: CardDef = CardDef {
            number: "T-HTGT",
            name: "Herotgt",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            traits: &[crate::TypeTrait::HERO], // the [Hero]-trait target the generalized predicate must accept
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &HERO_TGT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC"], false)); // the digivolving source
        g.players[0]
            .battle
            .push(inst(5, &["T-PLAIN", "BT21-088"], false)); // Tagiru w/ 1 under-card
        g.players[0].hand = vec!["T-HTGT".into()];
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
                e.decision().unwrap().kind.selection_kind(),
            );
            r = e.answer_choice(answer);
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 2,
            "digivolve cost 3 − 1 = 2 paid (the [Hero] target qualifies)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "Tagiru suspended (the cost)"
        );
        // The under-Tamer card moved onto the digivolving Digimon's bottom dv-cards.
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("digivolved source");
        assert_eq!(
            src.stack_bottom().map(String::as_str),
            Some("T-PLAIN"),
            "the under-Tamer card is the new bottom dv-card"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["BT21-088".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-088")),
            "Tagiru Akashi played from security for free"
        );
    }

    #[test]
    fn dna_cost_suspends_then_chooses_actual_source_for_placement() {
        static DNA: CardDef = CardDef {
            number: "T-HERO-DNA",
            name: "Hero DNA",
            card_type: CardType::Digimon,
            colors: &[Color::Red, Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            traits: &[crate::TypeTrait::HERO],
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Red),
                    level: Some(3),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Blue),
                    level: Some(3),
                },
                cost: 3,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HERO3, &PLAIN, &DNA]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle = vec![
            inst(1, &[HERO3.number], false),
            inst(2, &[PLAIN.number], false),
            inst(3, &[HERO3.number], false),
            inst(5, &[HERO3.number, CARD.number], false),
        ];
        g.players[0].hand = vec![DNA.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2]
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseMaterials { locations, .. } =
            e.decision().unwrap().kind.selection_kind()
        else {
            panic!(
                "DNA placement source choice: {:?}",
                e.decision().unwrap().kind
            )
        };
        let hosts: Vec<_> = locations
            .iter()
            .filter_map(|loc| loc.as_ref())
            .filter(|loc| loc.position.is_none())
            .map(|loc| loc.iid)
            .collect();
        assert_eq!(
            hosts,
            vec![1, 2],
            "only actual DNA sources, not every friendly Digimon"
        );
        let selected = locations
            .iter()
            .enumerate()
            .filter_map(|(index, loc)| {
                let loc = loc.as_ref()?;
                ((loc.iid == 5 && loc.position.is_some())
                    || (loc.iid == 2 && loc.position.is_none()))
                .then_some(index)
            })
            .collect();
        let tamer = e.game().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .unwrap();
        assert!(
            tamer.suspended,
            "the suspension cost settles before the placement selection"
        );
        assert_eq!(tamer.stack().len(), 2, "placement has not happened yet");
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![99])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(selected)), StepResult::Idle);
        assert_eq!(e.committed().memory, 8);
        let dna = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 100)
            .unwrap();
        assert_eq!(
            dna.stack(),
            &[
                HERO3.number.to_string(),
                PLAIN.number.to_string(),
                HERO3.number.to_string(),
                DNA.number.to_string()
            ]
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .unwrap()
                .stack()
                .len(),
            1
        );
    }
}
