//! BT18-006 Frimon（フリモン） — Digimon (Digi-Egg) / Purple / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [On Deletion] For each color your opponent's Digimon and Tamers have, trash the top
//!            card of your deck.
//! Security: (none)
//! Q&A: Q2908 — opponent has 1 red&blue Digimon and 1 red&yellow Tamer → 3 colors (red, blue, yellow)
//!      → trash 3 cards from the top of your deck. (Count the set of DISTINCT colors across the
//!      opponent's Digimon AND Tamers; duplicate colors count once.)
//!
//! References: §4-3-3, §15-8-3-5.

use crate::cards::prelude::*;

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // Distinct effective colors across the opponent's Digimon AND Tamers (Q2908).
    let mut colors: Vec<Color> = Vec::new();
    for inst in ctx.game.battle(opp) {
        let is_digimon_or_tamer = top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_digimon() || d.is_tamer());
        if !is_digimon_or_tamer {
            continue;
        }
        for col in ctx.game.effective_colors(ctx.registry, &inst.iid()) {
            if !colors.contains(&col) {
                colors.push(col);
            }
        }
    }
    if colors.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: colors.len() as u8,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-006",
    name: "フリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] For each color your opponent's Digimon and Tamers have, trash the top card of your deck.",
            "【消滅時】相手のデジモン/テイマーの色1色ごとに、自分のデッキの上から1枚破棄する。",
            "【消滅時】對方的數碼寶貝/馴獸師每有1種顏色，從我方卡組最上面廢除1張卡片。",
            "【消灭时】对方的数码宝贝/驯兽师每有1种颜色，丢弃我方卡组最上方的1张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 2-colour Digimon (red+blue) and a 2-colour Tamer (red+yellow) — Q2908: 3 distinct colours.
    static RB_DIGIMON: CardDef = CardDef {
        number: "T-RB",
        name: "RedBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RY_TAMER: CardDef = CardDef {
        number: "T-RY",
        name: "RedYellowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Red so the attacker (also one of the opponent's Digimon counted by the [On Deletion] colour
    // scan) does NOT add a 4th distinct colour — the Q2908 scenario is exactly {red, blue, yellow}.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Deletion]: the opponent has 1 red+blue Digimon and 1 red+yellow Tamer → 3 colours → trash 3
    // from the top of your deck (Q2908). The carrier is on p0; p1 owns the colourful board + the
    // attacker that deletes the carrier.
    #[test]
    fn trashes_top_per_distinct_opponent_color() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RB_DIGIMON, &RY_TAMER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn: p1 attacks and deletes p0's carrier
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // p0: the carrier (Frimon buried), suspended so it's a legal attack target.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT18-006", "T-CAR"], true));
        g.players[0].deck = vec!["T-CAR".into(); 5]; // ≥3 cards to trash
        // p1: a red+blue Digimon, a red+yellow Tamer (3 distinct colours), and the big attacker.
        g.players[1].battle.push(stack_of(10, &["T-RB"], false));
        g.players[1].battle.push(stack_of(11, &["T-RY"], false));
        g.players[1].battle.push(stack_of(12, &["T-ATK"], false));
        let deck_before = 5;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 12,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 3,
            "3 distinct opponent colours → trash 3 from the top of the deck (Q2908)"
        );
    }
}
