//! ST5-13 BlitzGreymon（ブリッツグレイモン） — Black Digimon, Lv.6, DP 12000, play cost 12, Mega, [Cyborg], Virus.
//! Digivolve: cost 4 from a Lv.5 Black.
//! Effect: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)  /
//!   [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's Digivolution cards to activate the
//!   effect below.)・1 of your Digimon gets +4000 DP until the end of your opponent's next turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §16-14, §16-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st5_13::MAIN_GATE;

use crate::decision::prompt::catalog::st5_13::DP_BUFF_PICK;

pub static CARD: CardDef = CardDef {
    number: "ST5-13",
    name: "ブリッツグレイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Mega,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
            "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's Digivolution cards to activate the effect below.)・1 of your Digimon gets +4000 DP until the end of your opponent's next turn.",
            "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・次の相手のターン終了時まで、自分のデジモン1体のDPを+4000する。",
            "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・在下一個對方回合結束前，我方1隻數碼寶貝的DP值+4000。",
            "【主要】《数码爆裂2》（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n·直到下个对方的回合结束时为止，我方1只数码宝贝的DP+4000。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            // F9: the SAME ＜Digi-Burst 2＞ gate `run` re-checks below, surfaced as the
            // §15-8-4 `condition` so `legal_actions` stops offering the activation once the
            // digivolution cards are spent (an unpayable cost can't be declared, §16-14).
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
                    let Some(iid) =
                        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_BUFF_PICK)?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::ModifyDp {
                        iid,
                        delta: 4000,
                        duration: Duration::UntilEndOfOpponentsNextTurn,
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
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digi_burst_trashes_two_and_buffs_a_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // BlitzGreymon over 2 digivolution cards ⇒ Digi-Burst 2 is payable.
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "T-BASE", "ST5-13"]));
        let mut e = Engine::new(g, &reg);
        // Sole friendly Digimon ⇒ forced self-target for the +4000.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["ST5-13".to_string()]); // 2 trashed
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-BASE").count(),
            2
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 16000); // 12000 + 4000
    }

    #[test]
    fn digi_burst_cannot_activate_without_two_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-BASE", "ST5-13"])); // only 1 under-card
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-BASE".to_string(), "ST5-13".to_string()]
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 12000); // unbuffed
    }

    #[test]
    fn security_attack_plus_one_checks_two_cards() {
        // <Security Attack +1>: attacking the player checks 1 + 1 = 2 security cards.
        let reg = Registry::new(vec![&CARD, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST5-13"]));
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

    // §15-7-4: declining the gate trashes nothing and buffs nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "T-BASE", "ST5-13"]));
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
        assert_eq!(crate::effective_dp(c, &reg, 1), 12000, "no +4000 DP");
    }
}
