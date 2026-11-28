//! BT13-071 Giromon（ギロモン） — Digimon / Black / Lv.5 / DP 8000 / play 8 / digivolve Black 3 from Lv.4
//! Traits: Mine · Form Ultimate · Attribute Vaccine
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!   opponent to attack it instead.)
//! [Inherited] [Opponent's Turn][Once Per Turn] When one of your Digimon becomes suspended, trash the
//!   top card of your opponent's security stack.
//! [Security] (none)
//!
//! - printed ＜Blocker＞ = `Property::Blocker` (engine-fixed §16-5).
//! - inherited `[Opponent's Turn][Once Per Turn]` (`When::WhenSuspended`, broadcast): when ONE OF THE
//!   CONTROLLER'S Digimon becomes suspended on the OPPONENT's turn, trash the top of the OPPONENT's
//!   security (mandatory — no "you may"). The §15-14-1 `[Once Per Turn]` is the engine OPT key.

use crate::cards::prelude::*;

fn inherited_suspended_trash_security(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller && m.facts.is_digimon && ctx.game.turn() != ctx.controller
    }) {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    // Mandatory trash — but skip the no-op when the opponent's security is already empty.
    if ctx.game.security_len(opp) == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-071",
    name: "ギロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINE],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Opponent's Turn][Once Per Turn]",
            "【相手のターン】[ターンに1回]",
            "【對方回合】［每回合1次］",
            "【对方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Opponent's Turn][Once Per Turn] When one of your Digimon becomes suspended, trash the top card of your opponent's security stack.",
            "【相手のターン】[ターンに1回]自分のデジモンがレストしたとき、相手のセキュリティを上から1枚破棄する。",
            "【對方回合】［每回合1次］我方數碼寶貝休息時，從對方安全區最上面廢除1張卡片。",
            "【对方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，丢弃对方安防区最上方的1张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_suspended_trash_security(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier (top) over Giromon so the inherited box is live, and whose suspension is the trigger.
    // It carries ＜Blocker＞ on its OWN top — Giromon's printed ＜Blocker＞ is its own keyword (live only
    // while Giromon is the top), so a buried Giromon does NOT lend ＜Blocker＞ to the carrier; the top
    // card must be the blocker for the block-suspend to happen.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT13-071"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // Inherited [Opp Turn]: on the opponent's turn, blocking with the carrier (a suspend of YOUR
    // Digimon) trashes the opponent's top security card.
    #[test]
    fn inherited_trashes_opp_security_when_your_digimon_suspends_on_opp_turn() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        // p0 carrier over Giromon — its ＜Blocker＞ suspend is "one of your Digimon becomes suspended".
        g.players[0]
            .battle
            .push(inst(1, &["BT13-071", "T-CAR"], false));
        g.players[1].battle.push(inst(10, &["T-FILL"], false)); // attacker
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        // p1 attacks the player; p0 blocks with the carrier (suspends it) → the inherited box fires.
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut blocked = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The ＜Blocker＞ gate: block with the carrier (iid 1).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) && !blocked => {
                    blocked = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].security.len() < before,
            "blocking (a suspend of your Digimon) trashed the opponent's top security card"
        );
    }
}
