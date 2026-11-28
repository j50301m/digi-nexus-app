//! BT1-022 Garudamon（ガルダモン） — Red Lv.5 Digimon, DP 7000, play cost 7, Ultimate, [Birdkin], Vaccine.
//! Digivolve: cost 3 from a Lv.4 Red.
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and
//!         survives the battle, it performs any security checks it normally would.)
//! Inherited: [Your Turn] When this Digimon is blocked, trigger ＜Draw 1＞. (Draw 1 card from
//!            your deck.)
//! Security: (none)
//!
//! Printed ＜Piercing＞ (§16-7) → `properties`. Inherited `[When this is blocked]` (live while
//! Garudamon is a digivolution card under the attacker): ＜Draw 1＞ for the controller, gated
//! `[Your Turn]` (`ctx.game.turn() == ctx.controller`).

use crate::cards::prelude::*;

fn when_blocked_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-022",
    name: "ガルダモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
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
    traits: &[crate::TypeTrait::BIRDKIN],
    properties: &[Property::Piercing],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this Digimon is blocked, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】このデジモンがブロックされたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】此數碼寶貝遭到格檔時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】当此数码宝贝被阻挡时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenBlocked,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.game.turn() == ctx.controller
            })), // [Your Turn]
            run: |ctx| when_blocked_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_piercing() {
        assert_eq!(CARD.properties, &[Property::Piercing]);
    }

    #[test]
    fn draws_when_blocked_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TOP, &BLOCKER, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, &["BT1-022", "T-TOP"]));
        g.players[1].battle.push(on_field(2, &["T-BLK"]));
        g.players[1].security = vec!["T-OPT".into()];
        g.players[0].deck = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // block
        assert_eq!(e.committed().players[0].hand.len(), 1); // drew 1
    }
}
