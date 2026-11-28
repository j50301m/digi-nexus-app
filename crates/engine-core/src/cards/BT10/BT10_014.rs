//! BT10-014 PileVolcamon（パイルボルケーモン） — Red Digimon, Lv.6, DP 11000, play cost 10, Mega, [Cyborg], Data.
//! Digivolve: Red Lv.5: Cost 3.
//! Effect: [When Digivolving] ＜Blitz＞
//!         [Your Turn] This Digimon gets +2000 DP.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT10-014",
    name: "パイルボルケーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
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
            "[When Digivolving] ＜Blitz＞ (If your opponent has 1 or more memory, this Digimon may attack.)",
            "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
            "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
            "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] +2000 DP: 11000 + 2000 on your turn; no bonus on the opponent's.
    #[test]
    fn your_turn_plus_2000() {
        let reg = Registry::new(vec![&CARD, &SOURCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["T-SRC", "BT10-014"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000 + 2000,
            "+2000 on your turn"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000,
            "no bonus on opponent's turn"
        );
    }

    // [When Digivolving]: digivolving into PileVolcamon grants self ＜Blitz＞ for the turn.
    #[test]
    fn when_digivolving_grants_blitz() {
        let reg = Registry::new(vec![&CARD, &SOURCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT10-014".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blitz),
            "gained ＜Blitz＞ on digivolve"
        );
    }
}
