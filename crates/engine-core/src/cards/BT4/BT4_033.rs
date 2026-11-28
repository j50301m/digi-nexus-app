//! BT4-033 ZeedGarurumon（ズィードガルルモン） — Blue Digimon, Lv.6, DP 12000, play cost 11, Mega, [Cyborg], Data,
//! rarity R.
//! Digivolve: Blue Lv.5: Cost 4.
//! Effect: [When Digivolving] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to
//!         activate the effect below.) ・Return 1 of your opponent's level 5 or lower Digimon to
//!         its owner's hand. Trash all of the digivolution cards of that Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_033::BOUNCE_PICK;

const WHEN_DIGIVOLVING_DIGI_BURST: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 2,
        may_decline: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let filter = Filter::opponent_digimon().max_level(5);
        let Some(target) = ctx.pick_digimon_prompt(filter, false, &BOUNCE_PICK)? else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT4-033",
    name: "ズィードガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::DigiBurst(2)],
    effect_texts: &[EffectText {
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
            "[When Digivolving] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's digivolution cards to activate the effect below.)・Return 1 of your opponent's level 5 or lower Digimon to its owner's hand. Trash all of the digivolution cards of that Digimon.",
            "【進化時】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・Lv.5以下の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
            "【進化時】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・將對方1隻LV5以下的數碼寶貝放回手牌。廢除該數碼寶貝所持有的進化元。",
            "【进化时】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・将对方1只等级不高于Lv.5的数码宝贝放回到其手牌中，丢弃该数码宝贝的所有进化源。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(WHEN_DIGIVOLVING_DIGI_BURST),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Oppsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_digivolving_burst_bounces_level_five_or_lower() {
        let reg = Registry::new(vec![&CARD, &BASE5, &OPP5, &OPP6, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        // ZeedGarurumon digivolved from a Lv.5 that itself had a digivolution card ⇒ ≥2 under it.
        g.players[0].battle.push(stack_of(1, &["T-FILL", "T-B5"]));
        g.players[0].hand = vec!["BT4-033".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        g.players[1].battle = vec![stack_of(10, &["T-OPP5"]), stack_of(11, &["T-OPP6"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseCards {
                min: 2,
                max: 2,
                allow_none: true,
                ..
            }
        ));
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        // Only the Lv.5 (iid 10) qualifies.
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &vec![10]),
            other => panic!("unexpected {other:?}"),
        }
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The 2 under-cards (T-FILL, T-B5) were trashed by the burst; only ZeedGarurumon remains.
        assert_eq!(c.players[0].battle[0].stack(), vec!["BT4-033".to_string()]);
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.5 bounced"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.6 untouched"
        );
    }
}
