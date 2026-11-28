//! BT4-049 Varodurumon（ヴァロドゥルモン） — Yellow Digimon, Lv.6, DP 11000, play cost 13, Mega, [Holy Bird], Vaccine.
//! Digivolve: cost 3 from a Lv.5 Yellow.
//! Effect: [Main] ＜Digi-Burst 3＞ (Trash 3 of this Digimon's digivolution cards to activate the
//!         effect below.) ・All of your opponent's Digimon get -4000 DP for the turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_049::BURST_GATE;

pub static CARD: CardDef = CardDef {
    number: "BT4-049",
    name: "ヴァロドゥルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::HOLY_BIRD],
    properties: &[Property::DigiBurst(3)],
    effect_texts: &[EffectText {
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
            "[Main] ＜Digi-Burst 3＞ (Trash 3 of this Digimon's digivolution cards to activate the effect below.)・All of your opponent's Digimon get -4000 DP for the turn.",
            "【メイン】≪デジバースト3≫（このデジモンの進化元を、選んで3枚破棄することで、以下の効果を発揮する）・このターンの間、相手のデジモン全てのDPを-4000する。",
            "【主要】《數碼爆裂3》（選擇並廢除3張此數碼寶貝的進化元卡，發揮以下的效果）・此回合內，對方全體數碼寶貝的DP值-4000。",
            "【主要】≪数码爆裂3≫（可选择并丢弃此数码宝贝的3张进化源，并发动以下效果）\n・本回合中，对方所有数码宝贝的DP-4000。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid
                    .clone()
                    .clone()
                    .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 3)
            })),
            stages: &EffectStage::By(CostClause {
                clause: CostClauseId::DigiBurst,
                offer: CostOffer::Optional(&BURST_GATE),
                payment: CostPlan::One(CostPart::DigiBurst {
                    count: 3,
                    may_decline: false,
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
                        controller: ctx.controller,
                        dp: -4000,
                        restriction: None,
                        max_digivolution_cards: None,
                        max_level: None,
                        suspended: None,
                        side: AuraSide::Opponent,
                        duration: Duration::ThisTurn,
                    }]))
                }),
            }),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digi_burst_three_debuffs_all_opponents() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // 3 digivolution cards under Varodurumon.
        g.players[0]
            .battle
            .push(stack_of(1, &["T-Y5", "T-Y5", "T-Y5", "BT4-049"]));
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        g.players[1].battle.push(stack_of(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        // Mass effect — the burst gate is the only decision.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["BT4-049".to_string()]); // 3 trashed
        assert_eq!(crate::effective_dp(c, &reg, 10), 3000); // 7000 − 4000
        assert_eq!(crate::effective_dp(c, &reg, 11), 3000);
    }

    #[test]
    fn unpayable_without_three_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-Y5", "T-Y5", "BT4-049"])); // only 2 under-cards
        let actions = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(!actions.contains(&Action::ActivateMain { iid: 1 }));
    }

    // §15-7-4: declining the burst gate trashes no digivolution card and debuffs nobody.
    #[test]
    fn declining_the_burst_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-Y5", "T-Y5", "T-Y5", "BT4-049"]));
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack().len(),
            4,
            "no digivolution card was trashed"
        );
        assert_eq!(crate::effective_dp(c, &reg, 10), 7000, "no debuff");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Main] is still declarable"
        );
    }
}
