//! ST6-13 CresGarurumon（クーレスガルルモン） — Purple Digimon, Lv.6, DP 12000, play cost 12, Mega, [Beast Knight], Data.
//! Digivolve: cost 4 from a Lv.5 Purple.
//! Effect: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)  /
//!   [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's Digivolution cards to activate the
//!   effect below.)・Play 1 purple level 3 Digimon card from your trash without paying its
//!   memory cost.
//! Inherited: (none)  /  Security: (none)
//!
//! References: Q1567, Q3663, §16-14.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st6_13::MAIN_GATE;

use crate::decision::prompt::catalog::st6_13::PLAY_PICK;

static DIGIBURST: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: Some(EffectCondition::AtActivation(|ctx| {
        ctx.self_iid
            .clone()
            .clone()
            .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 2)
    })),
    stages: &EffectStage::By(CostClause {
        clause: CostClauseId::DigiBurst,
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::DigiBurst {
            count: 2,
            may_decline: false,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let filter = CardFilter::any()
                .card_type(CardType::Digimon)
                .color(Color::Purple)
                .min_level(3)
                .max_level(3);
            let picks = ctx.pick_zone_cards_prompt(
                ctx.controller,
                CardZone::Trash,
                filter,
                1,
                1,
                &PLAY_PICK,
            )?;
            let Some(&index) = picks.first() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Trash,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST6-13",
    name: "クーレスガルルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Mega,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::BEAST_KNIGHT],
    // M3: declare the ＜Digi-Burst 2＞ icon so "a Digimon with ＜Digi-Burst＞" is
    // detectable by BT4 cards. Detection only — the burst behaviour is the `[Main]` body below.
    properties: &[Property::SecurityAttack(1), Property::DigiBurst(2)],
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
            "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's Digivolution cards to activate the effect below.)・Play 1 purple level 3 Digimon card from your trash without paying its memory cost.",
            "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場させる。",
            "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・從我方廢卡區中，使1張紫色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
            "【主要】《数码爆裂2》（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n·从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::staged(When::Main, DIGIBURST)],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE_LV3: CardDef = CardDef {
        number: "T-PL3",
        name: "Pl3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digi_burst_plays_a_purple_lv3_from_trash() {
        let reg = Registry::new(vec![&CARD, &BASE, &PURPLE_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "T-BASE", "ST6-13"])); // 2 digivolution cards
        g.players[0].trash = vec!["T-PL3".into()]; // a purple Lv.3 to revive
        let mut e = Engine::new(g, &reg);
        // Sole matching trash card (index 0) ⇒ forced pick.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["ST6-13".to_string()]); // 2 trashed
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-PL3".to_string()])
        ); // revived
        assert!(!c.players[0].trash.iter().any(|x| x == "T-PL3")); // left the trash
    }

    #[test]
    fn digi_burst_cannot_activate_without_two_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &BASE, &PURPLE_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-BASE", "ST6-13"])); // only 1 under-card
        g.players[0].trash = vec!["T-PL3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-BASE".to_string(), "ST6-13".to_string()]
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-PL3")); // nothing revived
    }

    #[test]
    fn security_attack_plus_one_checks_two_cards() {
        let reg = Registry::new(vec![&CARD, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST6-13"]));
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 1); // 2 of 3 checked
    }

    // Q3663 / Q1567: the cost runs first, so a purple Lv.3 the ＜Digi-Burst＞ itself just trashed
    // is a candidate for the play.
    #[test]
    fn a_just_trashed_digivolution_card_is_a_candidate() {
        let reg = Registry::new(vec![&CARD, &BASE, &PURPLE_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "T-BASE", "ST6-13"]));
        g.players[0].trash = vec![]; // the ONLY candidates are the two the cost trashes
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-BASE".to_string()]),
            "a card the cost trashed came back"
        );
        assert_eq!(c.players[0].trash.len(), 1, "the other one stayed trashed");
    }

    // §15-7-4: declining the gate trashes nothing and revives nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &PURPLE_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "T-BASE", "ST6-13"]));
        g.players[0].trash = vec!["T-PL3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack().len(),
            3,
            "no digivolution cards were trashed"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PL3"),
            "nothing was played from the trash"
        );
    }
}
