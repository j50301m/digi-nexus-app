//! EX12-031 MarineBullmon.
//! digimon; blue, yellow; play cost 7; level 5; DP 7000.
//! Traits: Mollusk, Shambala, TB.
//! Form: Ultimate. Attribute: Data.
//! Digivolve:
//! blue/yellow Lv.4: Cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Aquatic]/[Shambala] trait: Cost 3
//! ＜Decode (Lv.4 or lower w/[Aqua]/[Sea Animal] in any trait or w/[TB] trait)＞[On Play] [When Digivolving] By placing 1 level 6 or lower card with [Aqua] or [Sea Animal] in any of its traits or the [TB] trait from your hand as this Digimon's bottom digivolution card, return 1 of your opponent's Digimon with 1 or fewer digivolution cards to the hand.(Rule) Trait: Has [Aquatic] Type.
//! [Special Play Condition] Assembly -2: Lv.4 or lower card w/[Aqua]/[Sea Animal] in any trait or w/[TB] trait
//! Inherited:
//! ＜Decode (Lv.4 or lower w/[Aqua]/[Sea Animal] in any trait or w/[TB] trait)＞ (When this Digimon would leave the battle area other than in battle, you may play 1 specified Digimon card without paying the cost.)
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_031::PLACE_GATE;
use crate::decision::prompt::catalog::ex12_031::PLACE_PICK;
use crate::decision::prompt::catalog::ex12_031::RETURN_PICK;

/// "[Aqua] or [Sea Animal] in ANY of its traits, or the [TB] trait" — the shared 水棲 substring
/// family for the first two, exact [TB].
fn aqua_sea_or_tb(d: LiveCard<'_>) -> bool {
    has_aqua_trait(&d, &crate::card_query::catalog::ex12_031::TRAIT_CONTAINS_1)
        || crate::card_query::catalog::ex12_031::TRAIT_EXACT_1.matches(&d)
}

/// The Assembly slot: a Lv.≤4 card with the shared trait spec (Q6767: the bound applies to
/// every alternative).
fn assembly_lv4_aqua_sea_or_tb(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|l| l <= 4) && aqua_sea_or_tb(d)
}

/// The by-cost hand filter: a Lv.≤6 card with the shared trait spec.
fn lv6_or_lower_aqua_sea_or_tb(d: LiveCard<'_>) -> bool {
    d.printed_level().matches(|l| l <= 6) && aqua_sea_or_tb(d)
}

/// ＜Decode (Lv.4 or lower w/[Aqua]/[Sea Animal] in any trait or w/[TB] trait)＞ — the ONE spec
/// backing both the printed keyword and the inherited box (NEW-8 `is` substring pred).
static DEC: DecodeSpec = DecodeSpec {
    level: Some(4),
    level_or_lower: true,
    is: Some(aqua_sea_or_tb),
    ..DecodeSpec::EMPTY
};

/// `[On Play]`/`[When Digivolving]`: by placing 1 Lv.≤6 spec card from hand as this Digimon's
/// bottom digivolution card, return 1 opponent Digimon with ≤1 digivolution cards to the hand.
static ON_PLAY_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: lv6_or_lower_aqua_sea_or_tb,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            let bounce = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(1));
            if !bounce.is_empty()
                && let Some(target) = ctx
                    .pick_from_iids_prompt(bounce, 1, 1, &RETURN_PICK)?
                    .first()
                    .cloned()
            {
                ops.push(Op::ReturnToHand { iid: target });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX12-031",
    name: "マリンブルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::MOLLUSK,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    // (Rule) Trait: Has [Aquatic] Type (§4-23).
    rule_traits: &["水棲型"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.4 w/[Aquatic]/[Shambala] trait" = one trait line per alternative ([Aquatic] is
        // a real printed/rule Type here — exact, unlike the Decode spec's [Aqua] substring).
        DigivolveReq {
            traits: &["水棲型"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    // [Special Play Condition] Assembly -2: 1 Lv.≤4 card w/[Aqua]/[Sea Animal] in any trait or
    // w/[TB] trait (§7-3: flat discount, exact slot count).
    assembly: Some(AssemblyReq {
        discount: 2,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: assembly_lv4_aqua_sea_or_tb,
            count: 1,
        }]),
        distinct_names: false,
    }),
    properties: &[Property::Decode { spec: &DEC }],
    inherited_decode: &[&DEC],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] By placing 1 level 6 or lower card with [Aqua] or [Sea Animal] in any of its traits or the [TB] trait from your hand as this Digimon's bottom digivolution card, return 1 of your opponent's Digimon with 1 or fewer digivolution cards to the hand.",
            "【登場時】【進化時】自分の手札から、Lv.6以下の、特徴に「水棲」を含むか特徴「TB」を持つカード1枚をこのデジモンの進化元の下に置くことで、進化元が1枚以下の相手のデジモン1体を手札に戻す。",
            "【登場時】【進化時】從我方手牌中，將1張Lv.6以下、含有「水棲」特徵或擁有「TB」特徵的卡片放置在此數碼寶貝的進化元下面，並將對方1隻進化元卡在1張以下的數碼寶貝放回手牌。",
            "【登场时】【进化时】可从我方的手牌中，将1张等级不高于Lv.6，且特征中包含“水栖”或拥有“TB”特征的卡牌置于此数码宝贝的进化源最下方，并将对方1只进化源张数不多于1张的数码宝贝放回到其手牌中。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    // An [Aquatic]-type Lv.3 card — matches the spec ONLY via the "Aqua" SUBSTRING.
    static AQ3: CardDef = CardDef {
        number: "T-AQ331",
        name: "T-AQ331",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L331",
        name: "T-L331",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L431",
        name: "T-L431",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-BASE31",
        name: "T-BASE31",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // NEW-8: the "in any trait" halves are SUBSTRING matches; [TB] is exact.
    #[test]
    fn decode_spec_substring_semantics() {
        static SEA: CardDef = CardDef {
            number: "T-SEA31",
            name: "T-SEA31",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            traits: &[crate::TypeTrait::SEA_ANIMAL],
            ..CardDef::EMPTY
        };
        static AB: CardDef = CardDef {
            number: "T-AB31",
            name: "T-AB31",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            traits: &[crate::TypeTrait::AQUABEAST],
            ..CardDef::EMPTY
        };
        static TB4: CardDef = CardDef {
            number: "T-TB431",
            name: "T-TB431",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            traits: &[crate::TypeTrait::TB],
            ..CardDef::EMPTY
        };
        static BEAST5: CardDef = CardDef {
            number: "T-BST31",
            name: "T-BST31",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            traits: &[crate::TypeTrait::BEAST],
            ..CardDef::EMPTY
        };
        assert!(
            DEC.matches(&AQ3),
            "\"Aquatic\" contains \"Aqua\" — substring, not exact"
        );
        assert!(DEC.matches(&SEA), "\"Sea Animal\" matches");
        assert!(DEC.matches(&AB), "\"Aquabeast\" contains \"Aqua\"");
        assert!(DEC.matches(&TB4), "[TB] exact trait");
        assert!(!DEC.matches(&BEAST5), "no [Aqua]/[Sea Animal]/[TB]");
        assert!(
            !DEC.matches(&CARD),
            "a Lv.5 card exceeds the Decode Lv.≤4 cap"
        );
        // (Rule) [Aquatic] joins effective traits — this very card satisfies the trait half.
        assert!(aqua_sea_or_tb(LiveCard::loose(&CARD)));
        // The by-cost cap is Lv.≤6, the assembly cap Lv.≤4.
        assert!(
            lv6_or_lower_aqua_sea_or_tb(LiveCard::loose(&CARD)),
            "Lv.5 self fits the Lv.≤6 by-cost spec"
        );
        assert!(
            !assembly_lv4_aqua_sea_or_tb(LiveCard::loose(&CARD)),
            "Lv.5 fails the assembly Lv.≤4 cap"
        );
        assert!(assembly_lv4_aqua_sea_or_tb(LiveCard::loose(&AQ3)));
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-031");
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "2 standard + [Aquatic]/[Shambala] SDC lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["水棲型"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["シャンバラ"] && r.cost == 3)
        );
        let asm = CARD.assembly.as_ref().expect("assembly");
        let AssemblyMaterials::Slots(slots) = &asm.materials else {
            panic!("fixed printed slots")
        };
        assert_eq!(asm.discount, 2);
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].count, 1);
        assert!(CARD.rule_traits.contains(&"水棲型"));
        assert_eq!(
            CARD.inherited_decode.len(),
            1,
            "the inherited ＜Decode＞ shares the spec"
        );
    }

    // [On Play]: pay the by-cost (place the [Aquatic] Lv.3 at the stack bottom), then bounce the
    // ≤1-dv opponent Digimon; the 2-dv bystander is never a legal target.
    #[test]
    fn on_play_places_then_bounces_low_dv_opponent() {
        let reg = Registry::new(vec![&CARD, &AQ3, &L3, &L4]);
        let mut g = game();
        g.players[0].hand = vec!["EX12-031".into(), "T-AQ331".into()];
        g.players[1].battle.push(inst(10, &["T-L331", "T-L431"])); // 1 dv card — bounceable
        g.players[1]
            .battle
            .push(inst(11, &["T-L331", "T-L331", "T-L431"])); // 2 dv cards — excluded
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX12-031"))
            .expect("me");
        assert_eq!(
            me.stack(),
            vec!["T-AQ331".to_string(), "EX12-031".to_string()],
            "the by-cost card was placed at the BOTTOM"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤1-dv Digimon was returned to the hand"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-L431"),
            "the top card went to the owner's hand"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-L331"),
            "its digivolution card was trashed (§4-7-8)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 2-dv bystander was never a legal bounce target"
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card pays the by-cost then bounces the ≤1-dv opponent.
    #[test]
    fn when_digivolving_places_then_bounces_low_dv_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE4, &AQ3, &L3, &L4]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-BASE31"])); // Blue Lv.4 — matches the digivolve req
        g.players[0].hand = vec!["EX12-031".into(), "T-AQ331".into()];
        g.players[1].battle.push(inst(10, &["T-L331", "T-L431"])); // 1 dv card — bounceable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX12-031"))
            .expect("me");
        assert_eq!(
            me.stack(),
            vec![
                "T-AQ331".to_string(),
                "T-BASE31".to_string(),
                "EX12-031".to_string()
            ],
            "the by-cost card was placed at the BOTTOM"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤1-dv Digimon was returned to the hand"
        );
    }

    // Declining the gate places nothing and bounces nothing.
    #[test]
    fn on_play_decline_is_a_no_op() {
        let reg = Registry::new(vec![&CARD, &AQ3, &L3, &L4]);
        let mut g = game();
        g.players[0].hand = vec!["EX12-031".into(), "T-AQ331".into()];
        g.players[1].battle.push(inst(10, &["T-L431"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 5 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-AQ331".to_string()],
            "nothing placed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "nothing bounced"
        );
    }
}
