//! ST5-04 ToyAgumon（トイアグモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Puppet], Virus.
//! Digivolve: cost 0 from a Lv.2 Black.
//! Effect: (none)
//! Inherited: [End of Opponent's Turn] If your opponent didn't attack with a Digimon this
//!   turn, trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! N2 `[End of Opponent's Turn]` (§6-6): an inherited trigger fired for the NON-turn player
//! at the turn's end (`When::EndOfOpponentTurn`). The condition reads
//! `Game::digimon_attacked_this_turn` (set on any of the turn player's Digimon attack
//! declarations, §11-2) — "if your opponent didn't attack with a Digimon this turn".

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST5-04",
    name: "トイアグモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Rookie,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::PUPPET],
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
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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

    // p1's turn ends with memory still on p1's own side (§6-6-4 postpone): AdvancePhase fires
    // `[End of Your Turn]` + `[End of Opponent's Turn]` WITHOUT handover, so p0's draw is
    // isolated from any Draw-phase draw on the next turn.
    #[test]
    fn draws_when_opponent_did_not_attack() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // p1's (the opponent's) turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // §6-6-4: turn does NOT end → no handover, no Draw-phase draw
        // p0 controls a stack with ToyAgumon as a digivolution card (inherited box live).
        g.players[0].battle.push(stack_of(1, &["ST5-04", "T-HOST"]));
        g.players[0].deck = vec!["T-HOST".into()]; // 1 card to draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1); // ToyAgumon's <Draw 1> fired
        assert!(c.players[0].deck.is_empty());
        assert_eq!(c.turn, 1); // still p1's turn (postponed)
    }

    #[test]
    fn no_draw_when_opponent_attacked() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &SECOPT]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["ST5-04", "T-HOST"]));
        g.players[0].deck = vec!["T-HOST".into()];
        g.players[0].security = vec!["T-OPT".into()]; // something for the attacker to check
        g.players[1].battle.push(stack_of(2, &["T-ATK"])); // p1's attacker
        let mut e = Engine::new(g, &reg);
        // p1 attacks p0's player → sets `digimon_attacked_this_turn`.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        // End the turn (postponed): ToyAgumon's condition is now false ⇒ no draw.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.is_empty()); // no <Draw 1>
        assert_eq!(c.players[0].deck.len(), 1);
    }
}
