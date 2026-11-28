//! BT2-033 Agumon（アグモン） — Yellow Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Dinosaur], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [When Attacking] If you have 3 or more yellow Tamers in play, trigger ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)
//!
//! The single inherited box (`When::WhenAttacking`, `ActiveAt::Inherited`): fires when the Digimon
//! this card sits under attacks (a self-trigger on the host). Gated on the controller having ≥3
//! yellow Tamers in the battle area; ＜Draw 1＞ = `Op::Draw{n:1}`. A Tamer sits in the battle area,
//! so the count reads each instance's top card (static read).

use crate::cards::prelude::*;

/// How many yellow Tamers `player` controls in the battle area ("3 or more yellow Tamers").
fn yellow_tamers<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    player: Pid,
) -> usize {
    let registry = registry.read_registry();

    game.battle(player)
        .filter(|inst| {
            top_card_def(game, registry, inst.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
        })
        .count()
}

fn when_attacking_draw(ctx: &Ctx) -> RunResult {
    if yellow_tamers(ctx.game, ctx.registry, ctx.controller) < 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-033",
    name: "アグモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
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
    traits: &[crate::TypeTrait::DINOSAUR],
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
            "[When Attacking] If you have 3 or more yellow Tamers in play, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】黄の自分のテイマーが3体以上いるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】場上存在我方黃色馴獸師3隻以上時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】当我方场上存在3张或更多的黄色驯兽师时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_draw(ctx),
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
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YTAMER: CardDef = CardDef {
        number: "T-YTMR",
        name: "Yellowmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &HOST, &YTAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].deck = vec!["T-HOST".into()];
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-033", "T-HOST"])); // host with Agumon inherited
        g.players[1].battle.push({
            let mut i = stack_of(2, &["T-HOST"]);
            i.suspended = true; // a suspended target (§11-2-7-1)
            i
        });
        (reg, g)
    }

    #[test]
    fn draws_when_attacking_with_three_yellow_tamers() {
        let (reg, mut g) = base();
        g.players[0].battle.push(stack_of(3, &["T-YTMR"]));
        g.players[0].battle.push(stack_of(4, &["T-YTMR"]));
        g.players[0].battle.push(stack_of(5, &["T-YTMR"]));
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), hand_before + 1);
    }

    static RTAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Regression: the third "yellow Tamer" is counted by its CURRENT colour — a
    // printed-red Tamer an effect made yellow (§2-2 gained colour, Q1728) completes the three.
    // (The printed read counted 2 and drew nothing.)
    #[test]
    fn draws_when_the_third_tamer_is_yellow_only_by_effect() {
        let (_, mut g) = base();
        let reg = Registry::new(vec![&CARD, &HOST, &YTAMER, &RTAMER]);
        g.players[0].battle.push(stack_of(3, &["T-YTMR"]));
        g.players[0].battle.push(stack_of(4, &["T-YTMR"]));
        let mut third = stack_of(5, &["T-RTMR"]); // printed RED
        third.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(third);
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[],
        );
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before + 1,
            "the third Tamer is yellow NOW, so ＜Draw 1＞ fired"
        );
    }

    #[test]
    fn no_draw_with_only_two_yellow_tamers() {
        let (reg, mut g) = base();
        g.players[0].battle.push(stack_of(3, &["T-YTMR"]));
        g.players[0].battle.push(stack_of(4, &["T-YTMR"]));
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before,
            "only 2 yellow Tamers → no draw"
        );
    }
}
