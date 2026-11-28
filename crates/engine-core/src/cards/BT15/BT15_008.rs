//! BT15-008 Muchomon（ムーチョモン） — Digimon / Red / Lv.3 / DP 2000 / play 3 / digivolve Red 0 from Lv.2 /
//!   Rookie / Data / [Avian].
//! Effect: [Your Turn][Once Per Turn] When one of your red Digimon attacks a player, ＜Draw 1＞.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q2492, §11-2.

use crate::cards::prelude::*;

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking {
        iid: attacker,
        target: AttackTarget::Player,
        ..
    } = ctx.event.clone()
    else {
        return false;
    };
    if crate::find_instance(ctx.game, &attacker).is_none_or(|(owner, _)| owner != ctx.controller) {
        return false;
    }
    ctx.game
        .effective_colors(ctx.registry, &attacker)
        .contains(&Color::Red)
}

fn when_red_attacks_player(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-008",
    name: "ムーチョモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AVIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When one of your red Digimon attacks a player, ＜Draw 1＞.",
            "【自分のターン】［ターンに1回］赤の自分のデジモンがプレイヤーにアタックしたとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方紅色數碼寶貝攻擊玩家時，《1抽》。",
            "【我方的回合】[每回合1次]当我方的红色数码宝贝攻击玩家时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenYouAttack,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(attack_trigger)),
            run: |ctx| when_red_attacks_player(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_ATK: CardDef = CardDef {
        number: "T-RATK",
        name: "RedAtkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BLUE_ATK: CardDef = CardDef {
        number: "T-BATK",
        name: "BlueAtkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn][OPT] when one of your red Digimon attacks a player → Draw 1. Muchomon watches a
    // separate red attacker.
    #[test]
    fn red_attack_on_player_draws() {
        let reg = Registry::new(vec![&CARD, &RED_ATK, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-008"])); // Muchomon (the reactor)
        g.players[0].battle.push(inst(2, &["T-RATK"])); // the red attacker
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before + 1,
            "＜Draw 1＞ on red attack"
        );
    }

    // A non-red attacker → no draw.
    #[test]
    fn blue_attacker_no_draw() {
        let reg = Registry::new(vec![&CARD, &BLUE_ATK, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-008"]));
        g.players[0].battle.push(inst(2, &["T-BATK"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before,
            "non-red attacker → no draw"
        );
    }

    // Attacking a DIGIMON (not a player) → no draw.
    #[test]
    fn attack_on_digimon_no_draw() {
        let reg = Registry::new(vec![&CARD, &RED_ATK, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-008"]));
        g.players[0].battle.push(inst(2, &["T-RATK"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push({
            let mut i = inst(10, &["T-FILL"]);
            i.suspended = true; // a suspended (attackable) opponent Digimon
            i
        });
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before,
            "attack on a Digimon (not a player) → no draw"
        );
    }
}
