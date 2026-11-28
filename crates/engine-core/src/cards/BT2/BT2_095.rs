//! BT2-095 River of Power（アルティメットストリーム） — Blue Option, play cost 3.
//! Effect: [Main] Return up to 3 of your opponent's level 3 Digimon to their hand. (Trash all of
//!         the digivolution cards of those Digimon.)
//! Inherited: (none)
//! Security: (none)
//!
//! `[Main]`: a "up to 3" mass pick (label, no gate) of opponent LEVEL-3 Digimon (exactly level 3,
//! `min_level(3).max_level(3)`) → `Op::ReturnToHand` each. §4-7-8 trashes the bounced cards'
//! digivolution + link cards automatically (the parenthetical "Trash all …" clause).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_095::BOUNCE_PICK;

fn river_of_power(ctx: &Ctx) -> RunResult {
    let chosen = ctx.pick_digimons_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        0,
        3,
        &BOUNCE_PICK,
    )?;
    Ok(Outcome::Sequence(
        Simultaneous::ReturnToHand { targets: chosen }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-095",
    name: "アルティメットストリーム",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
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
            "[Main] Return up to 3 of your opponent's level 3 Digimon to their hand. (Trash all of the digivolution cards of those Digimon.)",
            "【メイン】Lv.3の相手のデジモン3体までを手札に戻す。そのデジモンの持つ進化元は破棄する。",
            "【主要】將對方至多3隻Lv.3的數碼寶貝放回手牌。廢除該數碼寶貝所持有的進化元卡。",
            "【主要】将对方最多3只Lv.3的数码宝贝放回到其手牌中，丢弃该数码宝贝的所有进化源。",
        ),
    }],
    effects: &[Effect::option_use(EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| river_of_power(ctx),
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lvl3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lvl4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn bounces_only_level_3_opponents() {
        let reg = Registry::new(vec![&CARD, &SRC, &LV3, &LV4, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // §4-22 blue source
        g.players[0].hand = vec!["BT2-095".into()];
        g.players[1].battle.push(inst(10, &["T-EGG", "T-L3"])); // Lv3 with a digivolution card
        g.players[1].battle.push(inst(11, &["T-L4"])); // Lv4 → not a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // bounced
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // Lv4 untouched
        assert!(c.players[1].hand.iter().any(|x| x == "T-L3"));
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG")); // §4-7-8 digivolution card trashed
    }
}
