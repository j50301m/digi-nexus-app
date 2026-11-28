//! BT20-002 Bebydomon（ベビドモン） — Digimon (Digi-Egg) / Blue / Lv.2 / In-Training / [Baby Dragon].
//! Effect: (none)
//! Inherited: [When Attacking] [Once Per Turn] If this Digimon has [Dracomon] or [Examon] in its
//!            text, ＜Draw 1＞.
//! Security: (none)
//! Q&A:
//!   Q4281: which printed boxes of a CARD carry "[X] in its text" — its name, traits, effects,
//!     inherited effects, (Rule) and its digivolution / DNA / DigiXros / burst / App Fusion / Link /
//!     Assembly requirements. It says nothing about a stack.
//!   Q4282: a different question — which cards let this inherited effect activate at all.
//!
//! References: §4-23-2.

use crate::cards::prelude::*;

fn inherited_when_attacking_draw(ctx: &Ctx) -> RunResult {
    let Event::Attacking { .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Gate: the CARRIER has [Dracomon] or [Examon] in its text (Q4281 for what counts on a card;
    // §4-23-2 for reading the TOP card's print).
    if !crate::card_query::catalog::bt20_002::TEXT_DRACOMONEXAMON.matches_top(
        ctx.game,
        ctx.registry,
        me,
    ) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-002",
    name: "ベビドモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BABY_DRAGON],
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
            "[When Attacking] [Once Per Turn] If this Digimon has [Dracomon] or [Examon] in its text, ＜Draw 1＞.",
            "【アタック時】[ターンに1回]このデジモンに「ドラコモン」/「エグザモン」の記述があるなら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若此數碼寶貝有記載「天龍獸」/「艾克薩獸」，《1抽》。",
            "【攻击时】[每回合1次]若此数码宝贝记述有“龙仔兽”/“艾可萨兽”，则《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_when_attacking_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier whose NAME has [Dracomon] in its text (name-contains catches it).
    static DRACO: CardDef = CardDef {
        number: "T-DRACO",
        name: "コアドラモン（ドラコモン系）",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A carrier WITHOUT [Dracomon]/[Examon] in its text (gate unmet).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking] + carrier has [Dracomon] in its text → draw 1.
    #[test]
    fn draws_one_when_carrier_has_dracomon_in_text() {
        let reg = Registry::new(vec![&CARD, &DRACO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-002", "T-DRACO"])); // attacker, Bebydomon buried
        g.players[0].deck = vec!["T-DRACO".into(); 3];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            before + 1,
            "carrier with [Dracomon] in its text drew 1 when attacking"
        );
    }

    // A stack with no [Dracomon]/[Examon]-text member anywhere — the gate is unmet either way.
    #[test]
    fn no_draw_when_carrier_lacks_the_text() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // A pure-Plainmon stack (no Bebydomon, no Dracomon/Examon-text card) — the gate must be unmet.
        g.players[0].battle.push(inst(1, &["T-PLAIN", "T-PLAIN"]));
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::DracomonExamon).matches_top(
                crate::state::Board::full(&g, 0),
                &reg,
                1
            ),
            "no [Dracomon]/[Examon] in text (and no Bebydomon egg) → gate unmet → no draw"
        );
    }

    // §4-23-2: this egg's OWN inherited box prints the tokens, so a stack read would meet the gate
    // from the buried card. The carrier's text is its TOP card's, and Plainmon prints neither.
    #[test]
    fn the_buried_egg_does_not_give_the_carrier_its_own_text() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-002", "T-PLAIN"]));
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before,
            "the buried egg's text is the egg's, not the carrier's — nothing was drawn"
        );
    }
}
