//! BT3-042 ClavisAngemon（クラヴィスエンジェモン） — Yellow Digimon, Lv.6, DP 10000, play cost 12, Mega, [Virtue], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect: [When Attacking] If you have 3 or fewer security cards, 1 of your opponent's Digimon
//!         gets -6000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! Printed `[When Attacking]` (`ActiveAt::Top`, fires for the attacking carrier): gated on the
//! controller having ≤3 security cards, then a labeled mandatory pick of 1 opponent Digimon →
//! `Op::ModifyDp{ -6000, ThisTurn }` (skip if the opponent has none).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_042::DP_DOWN_PICK;

fn when_attacking_dp_down(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "If you have 3 or fewer security cards" — gate.
    if ctx.game.security_len(p) > 3 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_DOWN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -6000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-042",
    name: "クラヴィスエンジェモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(12),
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
    traits: &[crate::TypeTrait::VIRTUE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have 3 or fewer security cards, 1 of your opponent's Digimon gets -6000 DP for the turn.",
            "【アタック時】自分のセキュリティが3枚以下のとき、このターンの間、相手のデジモン1体のDPを-6000する。",
            "【攻擊時】我方安全區有3張卡片以下時，在這個回合，對方1隻數碼寶貝的DP值-6000。",
            "【攻击时】当我方持有的安防卡牌不多于3张时，本回合中，对方1只数码宝贝的DP-6000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_dp_down(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // With ≤3 security, attacking the player asks for an opponent Digimon to drop -6000 for the turn.
    #[test]
    fn when_attacking_drops_opponent_dp_with_few_security() {
        let reg = Registry::new(vec![&CARD, &FOE, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT3-042"])); // the attacker
        g.players[0].security = vec!["T-OPT".into()]; // 1 ≤ 3
        g.players[1].battle.push(stack_of(10, &["T-FOE"])); // the -6000 target
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 10), 3000, "9000 - 6000");
    }

    // With 4+ security the gate fails — no decision, opponent DP untouched.
    #[test]
    fn no_dp_drop_with_four_or_more_security() {
        let reg = Registry::new(vec![&CARD, &FOE, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT3-042"]));
        g.players[0].security = vec!["T-OPT".into(); 4]; // 4 > 3
        g.players[1].battle.push(stack_of(10, &["T-FOE"]));
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            9000,
            "unchanged"
        );
    }
}
