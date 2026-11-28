//! ST5-06 Greymon（グレイモン） — Black Digimon, Lv.4, DP 4000, play cost 4, Champion, [Dinosaur], Virus.
//! Digivolve: cost 2 from a Lv.3 Black.
//! Effect: (none)
//! Inherited: [End of Opponent's Turn] If your opponent didn't attack with a Digimon this
//!   turn, trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! Same N2 inherited `[End of Opponent's Turn]` <Draw 1> as ST5-04 ToyAgumon — fired for the
//! NON-turn player at the turn's end, gated on `Game::digimon_attacked_this_turn`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST5-06",
    name: "グレイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Champion,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Opponent's Turn]",
            "【相手のターン終了時】",
            "【對方回合結束時】",
            "【对方的回合结束时】",
        )),
        text: PromptText::new(
            "[End of Opponent's Turn] If your opponent didn't attack with a Digimon this turn, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【相手のターン終了時】このターンに相手のデジモンが一度もアタックしていないなら、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【對方回合結束時】在此回合若對方的數碼寶貝都沒發動攻擊，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【对方的回合结束时】本回合中，若对方的数码宝贝没有进行过攻击，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfOpponentTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if ctx.game.digimon_attacked_this_turn() {
                    Ok(Outcome::Nothing)
                } else {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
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

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        stack_of(iid, &[card])
    }

    #[test]
    fn digivolves_from_black_lv3_for_cost_two() {
        let reg = Registry::new(vec![&CARD, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-LV3"));
        g.players[0].hand.push("ST5-06".into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 3); // 5 − 2
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-LV3", "ST5-06"]
        );
    }

    #[test]
    fn inherited_draws_when_opponent_did_not_attack() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // §6-6-4 postpone → no handover/Draw-phase draw
        g.players[0].battle.push(stack_of(1, &["ST5-06", "T-HOST"]));
        g.players[0].deck = vec!["T-HOST".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand.len(), 1);
    }

    #[test]
    fn inherited_no_draw_when_opponent_attacked() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &SECOPT]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // §6-6-4 postpone
        g.players[0].battle.push(stack_of(1, &["ST5-06", "T-HOST"]));
        g.players[0].deck = vec!["T-HOST".into()];
        g.players[0].security = vec!["T-OPT".into()];
        g.players[1].battle.push(stack_of(2, &["T-ATK"])); // p1's attacker
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert!(e.committed().players[0].hand.is_empty()); // opponent attacked ⇒ no <Draw 1>
    }
}
