//! EX7-002 Hiyarimon（ヒヤリモン） — Blue Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [When Attacking] [Once Per Turn] If your opponent has no Digimon with digivolution
//!            cards, ＜Draw 1＞.
//! Security: (none)
//!
//! - Inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Inherited`):
//!   fires on the carrying Digimon's attack. Conditional on the controller's opponent having NO
//!   field Digimon carrying ≥1 digivolution card (`opponent_has_evolved_digimon`, the BT8-002
//!   idiom — Q1693: also met when the opponent has no Digimon at all). If satisfied → ＜Draw 1＞
//!   (`Op::Draw { n: 1 }`). `[Once Per Turn]` is engine-keyed via `once_per_turn: true`.

use crate::cards::prelude::*;

/// Whether the controller's opponent has ANY field Digimon carrying ≥1 digivolution card.
fn opponent_has_evolved_digimon(ctx: &Ctx) -> bool {
    let opp = 1 - ctx.controller;
    {
        ctx.game.battle(opp).any(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
                && digivolution_card_count(ctx.game, inst.iid()) >= 1
        })
    }
}

/// `[When Attacking][Once Per Turn]`: if the opponent has no dv-card Digimon, ＜Draw 1＞.
fn when_attacking(ctx: &Ctx) -> RunResult {
    if opponent_has_evolved_digimon(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-002",
    name: "ヒヤリモン",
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
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If your opponent has no Digimon with digivolution cards, ＜Draw 1＞.",
            "【アタック時】[ターンに1回]進化元を持つ相手のデジモンがいないなら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若場上不存在對方持有進化元的數碼寶貝，《1抽》。",
            "【攻击时】[每回合1次]若对方场上不存在持有进化源的数码宝贝，则《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 carrier so Hiyarimon's inherited [When Attacking] is live.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OEGG: CardDef = CardDef {
        number: "T-OEGG",
        name: "Oeggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0].deck = vec!["T-TOP".into(); 3];
        g
    }

    // Inherited [When Attacking]: the opponent has only a bare (dv-card-less) Digimon → ＜Draw 1＞.
    #[test]
    fn draws_when_opponent_has_no_dv_card_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OEGG]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-002", "T-TOP"]));
        let mut bare = inst(10, &["T-OPP"]); // 0 digivolution cards
        bare.suspended = true; // attackable, so no security check muddies the board
        g.players[1].battle.push(bare);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "＜Draw 1＞ landed");
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // REVERT-PROOF: an opponent Digimon WITH a digivolution card blocks the draw.
    #[test]
    fn no_draw_when_opponent_has_dv_card_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OEGG]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-002", "T-TOP"]));
        let mut evolved = inst(10, &["T-OEGG", "T-OPP"]); // 1 dv card under the top
        evolved.suspended = true;
        g.players[1].battle.push(evolved);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "no draw while the opponent has a Digimon with digivolution cards"
        );
        assert_eq!(c.players[0].deck.len(), 3);
    }

    // Q1693: no opponent Digimon at all also satisfies "no Digimon with digivolution cards".
    #[test]
    fn draws_when_opponent_has_no_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-002", "T-TOP"]));
        g.players[1].security = vec!["T-OPP".into(), "T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "＜Draw 1＞ with no opponent Digimon at all (Q1693)"
        );
    }
}
