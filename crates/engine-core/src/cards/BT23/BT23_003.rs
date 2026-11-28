//! BT23-003 Motimon（モチモン） — Digi-Egg / Black / Lv.2 / In-Training / [Lesser]/[CS].
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When any of your [CS] trait Option cards are placed in
//!            the battle area, this Digimon may attack.
//! Security: (none)
//!
//! References: Q2698, §16-16.

use crate::cards::prelude::*;

/// Inherited `[Your Turn][OPT]`: one of YOUR [CS] Options entered the battle area → the carrier
/// may attack.
fn inherited_cs_option_placed_attack(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionPlacedInBattle { iid, owner } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if owner != ctx.controller {
        return Ok(Outcome::Nothing); // "any of YOUR … Option cards"
    }
    if !top_card_def(ctx.game, ctx.registry, iid)
        .is_some_and(|d| crate::card_query::catalog::bt23_003::TRAIT_EXACT_1.matches(&d))
    {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.current_attack().is_some() {
        return Ok(Outcome::Nothing); // Q2698 idiom: no attack declaration mid-attack
    }
    Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
        attacker: me,
        suspend: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-003",
    name: "モチモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::CS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When any of your [CS] trait Option cards are placed in the battle area, this Digimon may attack.",
            "【自分のターン】[ターンに1回]バトルエリアに特徴に「CS」を持つ自分のオプションカードが置かれたとき、このデジモンでアタックできる。",
            "【我方回合】［每回合1次］我方擁有「CS」特徵的行動卡放置在戰鬥區時，可使用此數碼寶貝進行攻擊。",
            "【我方的回合】[每回合1次]当我方战斗区中放置拥有“CS”特征的选项卡牌时，可以用此数码宝贝进行攻击。",
        ),
    }],
    effects: &[Effect::new(
        When::OptionPlacedInBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_cs_option_placed_attack(ctx),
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
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [CS] Option whose [Main] places itself in the battle area (drives the broadcast).
    static CS_OPT: CardDef = CardDef {
        number: "T-CSOPT",
        name: "CsOpt",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::CS],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisOptionInBattle,
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A NON-[CS] Option placer — the trait gate must reject it.
    static PLAIN_OPT: CardDef = CardDef {
        number: "T-PLOPT",
        name: "PlainOpt",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisOptionInBattle,
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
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

    fn run_option(opt: &'static str, accept_attack: bool) -> Game {
        let reg = Registry::new(vec![&CARD, &TOP, &CS_OPT, &PLAIN_OPT, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-003", "T-TOP"])); // carrier, Motimon buried
        g.players[0].hand = vec![opt.into()];
        g.players[1].security = vec!["T-SEC".into()]; // weak security — the carrier survives
        g.players[1].deck = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The EndOfTurnAttack target pick: 0 = decline, 1 = player.
                DecisionKind::ChooseMode { .. } => {
                    e.answer_choice(Answer::Number(if accept_attack { 1 } else { 0 }))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        e.committed().clone()
    }

    // A [CS] Option placed in battle → the carrier may attack (the player picks "player").
    #[test]
    fn cs_option_placed_lets_carrier_attack() {
        let c = run_option("T-CSOPT", true);
        assert_eq!(
            c.players[1].security.len(),
            0,
            "the granted attack checked security"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the carrier suspended on the attack declaration"
        );
    }

    // The "may": declining leaves the board untouched.
    #[test]
    fn attack_may_be_declined() {
        let c = run_option("T-CSOPT", false);
        assert_eq!(
            c.players[1].security.len(),
            1,
            "declined — no attack happened"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the carrier stayed unsuspended"
        );
    }

    // A non-[CS] Option → the trait gate rejects (no attack offer at all).
    #[test]
    fn non_cs_option_does_not_trigger() {
        let c = run_option("T-PLOPT", true);
        assert_eq!(c.players[1].security.len(), 1, "no attack was offered");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the carrier stayed unsuspended"
        );
    }
}
