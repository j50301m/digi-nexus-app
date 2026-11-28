//! BT5-036 Renamon（レナモン） — Yellow Digimon, Lv.3, DP 3000, play cost 4, Rookie, [Beastkin], Data.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Play] 1 of your opponent's Digimon gains ＜Security Attack -1＞ (This Digimon checks
//!         1 fewer security cards) until the end of your opponent's next turn.
//! Inherited: (none)
//! Security: (none)
//!
//! [On Play]: pick 1 opponent Digimon, grant ＜Security Attack -1＞ until the end of the opponent's
//! next turn (`Op::GrantKeyword { Kw::SecurityAttack(-1), UntilEndOfOpponentsNextTurn }`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_036::PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-1),
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-036",
    name: "レナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] 1 of your opponent's Digimon gains ＜Security Attack -1＞ (This Digimon checks 1 fewer security cards) until the end of your opponent's next turn.",
            "【登場時】次の相手のターン終了時まで、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックするセキュリティの枚数-1）を与える。",
            "【登場時】在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認安全區的張數-1）。",
            "【登场时】直到下个对方的回合结束时为止，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn on_play_grants_security_attack_minus_one() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[1].battle.push(on_field(5, "T-OPP"));
        g.players[0].hand = vec!["BT5-036".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![5]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            5,
            Property::SecurityAttack(-1)
        ));
    }
}
