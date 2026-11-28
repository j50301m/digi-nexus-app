//! BT5-057 Rosemon（ロゼモン） — Green Digimon, Lv.6, DP 11000, play cost 12, Mega, [Fairy], Data.
//! Digivolve: Green Lv.5: Cost 3.
//! Effect: [Main] ＜Digi-Burst 3＞ (Trash 3 of this Digimon's Digivolution cards to activate the
//!         effect below.)
//!         ・All of your Digimon with ＜Digi-Burst＞ gain ＜Security Attack +1＞ (This Digimon checks
//!         1 additional security card) for the turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_057::MAIN_GATE;

const MAIN_DIGIBURST_GRANT: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 3,
        may_decline: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // `Filter::has_keyword(DigiBurst(n))` would pin a single count, so scan + filter.
        Ok(Outcome::Sequence(vec![Op::AddTimedAura {
            suspended: None,
            recipient: Some(AuraRecipient::DigiBurst),
            controller: ctx.controller,
            dp: 0,
            keyword: Some(Kw::SecurityAttack(1)),
            requires_keyword: None,
            attack_unsuspended_scope: None,
            restriction: None,
            immunity: None,
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Own,
            duration: Duration::ThisTurn,
        }]))
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT5-057",
    name: "ロゼモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::FAIRY],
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
            "[Main] ＜Digi-Burst 3＞ (Trash 3 of this Digimon's Digivolution cards to activate the effect below.)・All of your Digimon with ＜Digi-Burst＞ gain ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.",
            "【メイン】≪デジバースト3≫（このデジモンの進化元を、選んで3枚破棄することで、以下の効果を発揮する）・このターンの間、≪デジバースト≫を持つ自分のデジモン全ては≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
            "【主要】《數碼爆裂3》（選擇並廢除3張此數碼寶貝的進化元卡，發揮以下的效果）・此回合內，我方持有《數碼爆裂》的數碼寶貝全體獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
            "【主要】≪数码爆裂3≫（可选择并丢弃此数码宝贝的3张进化源，并发动以下效果）\n・本回合中，我方所有拥有《数码爆裂》效果的数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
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
            stages: &EffectStage::By(MAIN_DIGIBURST_GRANT),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 ＜Digi-Burst＞ Digimon (a grant recipient).
    static BURST_DIGI: CardDef = CardDef {
        number: "T-BD",
        name: "Burstmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::DigiBurst(2)],
        ..CardDef::EMPTY
    };
    // A plain Digimon with NO ＜Digi-Burst＞ — NOT a recipient.
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn has_secatk(g: &Game, reg: &Registry, inst: &Instance) -> bool {
        crate::has_keyword(g, reg, inst.iid, Property::SecurityAttack(1))
    }

    // ＜Digi-Burst 3＞: with 3 digivolution cards under Rosemon, the [Main] trashes them and grants
    // ＜Security Attack +1＞ to all the controller's ＜Digi-Burst＞ Digimon — including Rosemon itself
    // (it carries ＜Digi-Burst 3＞), but NOT the plain one.
    #[test]
    fn main_burst_grants_secatk_to_digiburst_digimon() {
        let reg = Registry::new(vec![&CARD, &BURST_DIGI, &PLAIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // Rosemon over 3 digivolution cards ⇒ ＜Digi-Burst 3＞ payable.
        g.players[0]
            .battle
            .push(stack_of(1, &["T-FILL", "T-FILL", "T-FILL", "BT5-057"]));
        g.players[0].battle.push(stack_of(2, &["T-BD"])); // a ＜Digi-Burst＞ Digimon
        g.players[0].battle.push(stack_of(3, &["T-PL"])); // a plain Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        ); // accept the gate
        let c = e.committed();
        // The 3 digivolution cards were trashed (only Rosemon's top remains).
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1)
        );
        assert!(has_secatk(
            e.committed(),
            &reg,
            c.players[0].battle.iter().find(|i| i.iid == 2).unwrap()
        )); // ＜Digi-Burst＞ → granted
        assert!(!has_secatk(
            e.committed(),
            &reg,
            c.players[0].battle.iter().find(|i| i.iid == 3).unwrap()
        )); // plain → not granted
        assert!(has_secatk(
            e.committed(),
            &reg,
            c.players[0].battle.iter().find(|i| i.iid == 1).unwrap()
        )); // Rosemon has ＜Digi-Burst 3＞ → granted itself
    }

    // ＜Digi-Burst 3＞ gate: fewer than 3 digivolution cards ⇒ the [Main] can't be activated.
    #[test]
    fn main_unavailable_below_three_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &BURST_DIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // Only 2 digivolution cards under Rosemon ⇒ not payable.
        g.players[0]
            .battle
            .push(stack_of(1, &["T-FILL", "T-FILL", "BT5-057"]));
        g.players[0].battle.push(stack_of(2, &["T-BD"]));
        let mut e = Engine::new(g, &reg);
        // The condition gates the activation out → no-op.
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(3),
            "no burst paid"
        );
        assert!(!has_secatk(
            e.committed(),
            &reg,
            c.players[0].battle.iter().find(|i| i.iid == 2).unwrap()
        ));
    }

    // §15-7-4: declining the gate trashes nothing and grants nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BURST_DIGI, &PLAIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-FILL", "T-FILL", "T-FILL", "BT5-057"]));
        g.players[0].battle.push(stack_of(2, &["T-BD"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(4),
            "no digivolution cards were trashed"
        );
        assert!(!has_secatk(
            e.committed(),
            &reg,
            c.players[0].battle.iter().find(|i| i.iid == 2).unwrap()
        ));
    }
}
