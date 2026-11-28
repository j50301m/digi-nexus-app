//! BT11-002 Wanyamon（ワニャモン） — Blue Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If you have a blue Tamer in play, ＜Draw 1＞. (Draw 1
//!            card from your deck.)
//! Security: (none)
//!
//! The egg's printed `[When Attacking]` IS its inherited box (`ActiveAt::Inherited`, a self-trigger
//! on the carrier when it attacks). Gate: the controller has a blue Tamer in play → ＜Draw 1＞.
//! `[Once Per Turn]` throttles it. A blue Tamer = a battle-area Tamer-top whose printed colours
//! include blue (a 2-colour blue Tamer counts).

use crate::cards::prelude::*;

fn when_attacking_cond_draw(ctx: &Ctx) -> RunResult {
    let has_blue_tamer = ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Blue))
    });
    if has_blue_tamer {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT11-002",
    name: "ワニャモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If you have a blue Tamer in play, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】[ターンに1回]青の自分のテイマーがいるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］場上存在我方藍色馴獸師時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当我方的场上存在蓝色驯兽师时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_cond_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "BlueTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn run_with_tamer(tamer: &'static str) -> usize {
        run_with_tamer_inst(inst(2, &[tamer]))
    }

    fn run_with_tamer_inst(tamer: Instance) -> usize {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &BLUE_TAMER, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // An attacker carrying Wanyamon as a digivolution card (inherited box live) + a Tamer.
        g.players[0].battle.push(inst(1, &["BT11-002", "T-ATK"]));
        g.players[0].battle.push(tamer);
        g.players[0].deck = vec!["T-ATK".into(); 3];
        // Opponent has a player to attack (no Digimon → no block, attack resolves).
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        e.committed().players[0].hand.len()
    }

    #[test]
    fn draws_when_blue_tamer_in_play() {
        assert_eq!(
            run_with_tamer("T-BT"),
            1,
            "[When Attacking] with a blue Tamer drew 1"
        );
    }

    #[test]
    fn no_draw_without_blue_tamer() {
        assert_eq!(run_with_tamer("T-RT"), 0, "no blue Tamer → no draw");
    }

    // Regression: "a blue Tamer in play" is the Tamer's CURRENT colour. A printed-red
    // Tamer an effect made blue (§2-2 gained colour, Q1728) IS a blue Tamer — the draw fires. (The
    // printed read answered "red" and drew nothing.)
    #[test]
    fn draws_when_the_tamer_is_blue_only_by_effect() {
        let mut tamer = inst(2, &["T-RT"]); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        assert_eq!(
            run_with_tamer_inst(tamer),
            1,
            "the Tamer is blue NOW ⇒ drew 1"
        );
    }
}
