//! BT1-017 Birdramon（バードラモン） — Red Lv.4 Digimon, DP 4000, play cost 4, Champion, [Giant Bird], Vaccine.
//! Digivolve: cost 2 from a Lv.3 Red.
//! Effect: [On Play] 1 of your Digimon gains ＜Security Attack +1＞ (This Digimon checks 1
//!         additional security card) for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! [On Play]: a MANDATORY pick of 1 of your Digimon (min 1; forced if only one, including
//! itself) that gains ＜Security Attack +1＞ for the turn (`Op::GrantKeyword`, `ThisTurn`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_017::GRANT_SA;

fn grant_security_attack(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_SA)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![iid],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-017",
    name: "バードラモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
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
            "[On Play] 1 of your Digimon gains ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.",
            "【登場時】このターンの間、自分のデジモン1体は≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
            "【登場時】此回合內，我方1隻數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
            "【登场时】本回合中，我方的1只数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| grant_security_attack(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn grants_security_attack_to_chosen_digimon() {
        let reg = Registry::new(vec![&CARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT1-017".into()];
        g.players[0].battle.push(on_field(10, "T-ALLY")); // an existing friendly target
        let mut e = Engine::new(g, &reg);
        // [On Play] pauses to pick which of your Digimon gains the keyword (§: even a
        // forced single target is shown/confirmed; here there are two candidates).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let ally = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("ally on field");
        assert!(
            ally.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Keyword(Kw::SecurityAttack(1))))
        );
    }
}
