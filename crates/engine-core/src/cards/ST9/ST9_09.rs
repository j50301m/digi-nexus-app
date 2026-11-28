//! ST9-09 Stingmon（スティングモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion, [Insectoid], Free.
//! Digivolve: cost 2 from a Lv.3 Green or Blue.
//! Effect: When you would play this card from your hand, if you have a blue Digimon in play,
//!         reduce its play cost by 1.
//! Inherited: [When Attacking] If you have a blue Digimon in play, ＜Draw 1＞. (Draw 1 card
//!            from your deck.)
//! Security: (none)
//!
//! A: `play_cost_mods` self-reduction (-1 with a blue in play). Inherited `[When Attacking]`
//! draw 1 gated on the same blue-in-play condition (the green-side mirror of ST9-04).

use crate::cards::prelude::*;

fn has_blue_digimon(ctx: &PersistentCtx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_digimon() && d.has_color(Color::Blue))
    })
}

// A §7-1-3: -1 play cost while the controller has a blue Digimon in play (else 0).
fn blue_play_discount(ctx: &PersistentCtx) -> i32 {
    if has_blue_digimon(ctx) { 1 } else { 0 }
}

fn inherited_attack_draw(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::your_digimon().color(Color::Blue))
        .is_empty()
    {
        Ok(Outcome::Nothing)
    } else {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST9-09",
    name: "スティングモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
        },
        DigivolveReq {
            colors: &[Color::Blue],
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
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
    play_cost_mods: &[PlayCostMod {
        reduction: blue_play_discount,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have a blue Digimon in play, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】青の自分のデジモンがいるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】場上存在我方藍色數碼寶貝時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】当我方的场上存在蓝色数码宝贝时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_attack_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn memory_after_play(with_blue: bool) -> i32 {
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        if with_blue {
            g.players[0].battle.push(stack_of(1, &["T-BLUE"]));
        }
        g.players[0].hand = vec!["ST9-09".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        e.committed().memory
    }

    #[test]
    fn play_cost_reduced_by_1_with_a_blue() {
        assert_eq!(memory_after_play(true), 7); // 4 → 3
    }

    #[test]
    fn full_cost_without_a_blue() {
        assert_eq!(memory_after_play(false), 6); // 4
    }

    // Regression: "a blue Digimon in play" is the Digimon's CURRENT colour. A
    // printed-green Digimon an effect made blue (§2-2 gained colour, Q1728) IS blue — the −1
    // applies. (The printed read answered "green" and charged the full 4.)
    #[test]
    fn play_cost_reduced_by_a_digimon_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        let mut ally = stack_of(1, &["T-TOP"]); // printed GREEN
        ally.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(ally);
        g.players[0].hand = vec!["ST9-09".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            e.committed().memory,
            7,
            "the ally is blue NOW ⇒ cost 4 → 3, 10 − 3 = 7"
        );
    }

    fn hand_after_attack(with_blue: bool) -> usize {
        let reg = Registry::new(vec![&CARD, &BLUE, &TOP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST9-09", "T-TOP"])); // Stingmon under attacker
        if with_blue {
            g.players[0].battle.push(stack_of(2, &["T-BLUE"]));
        }
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        e.committed().players[0].hand.len()
    }

    #[test]
    fn inherited_draws_when_attacking_with_a_blue() {
        assert_eq!(hand_after_attack(true), 1); // drew 1
    }

    #[test]
    fn inherited_no_draw_without_a_blue() {
        assert_eq!(hand_after_attack(false), 0);
    }
}
