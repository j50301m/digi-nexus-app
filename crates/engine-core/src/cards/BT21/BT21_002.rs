//! BT21-002 Gurimon（グリモン） — Digi-Egg / Red / Lv.2 / In-Training / [Lesser]/[Hero].
//! Effect: (none)
//! Inherited: [When Attacking] [Once Per Turn] If this Digimon has [Gammamon] in its text or the
//!            [Hero] trait, ＜Draw 1＞.
//! Security: (none)
//! Q&A: Q4519 — "[X] in its text" = a card whose name, traits, effects, inherited effects, (Rule),
//!      digivolution / DNA / DigiXros / burst / App Fusion / Link / Assembly requirements contain the
//!      token. For "this Digimon", §4-23-2 reads the TOP card's own print — a buried digivolution
//!      card's text is that card's, not the Digimon's.

use crate::cards::prelude::*;

/// The §4-23 gate, both halves read on the carrier's top card (§4-23-2): [Gammamon] in its text,
/// or the [Hero] trait.
fn carrier_has_gammamon_text_or_hero<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    iid: Iid,
) -> bool {
    let registry = registry.read_registry();

    let Some(inst) = game.instance(&iid) else {
        return false;
    };
    // §4-23-2: "このデジモンに「ガンマモン」の記述がある" is its TOP card's own print — a
    // digivolution card's text is that card's. Q2080: a rename changes what the top has in its text.
    if top_card_def(game, registry, inst.iid())
        .is_some_and(|d| crate::card_query::catalog::bt21_002::TEXT_GAMMAMON.matches(&d))
    {
        return true;
    }
    // "the [Hero] trait" — the Digimon's own (top card) effective traits.
    top_card_def(game, registry, inst.iid())
        .is_some_and(|d| crate::card_query::catalog::bt21_002::TRAIT_EXACT_1.matches(&d))
}

fn inherited_when_attacking_draw(ctx: &Ctx) -> RunResult {
    let Event::Attacking { .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !carrier_has_gammamon_text_or_hero(ctx.game, ctx.registry, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-002",
    name: "グリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::HERO],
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
            "[When Attacking] [Once Per Turn] If this Digimon has [Gammamon] in its text or the [Hero] trait, ＜Draw 1＞.",
            "【アタック時】[ターンに1回]このデジモンに「ガンマモン」の記述があるか特徴に「ヒーロー」を持つなら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若此數碼寶貝有記載「伽馬獸」或擁有「英雄」特徵，《1抽》。",
            "【攻击时】[每回合1次]若此数码宝贝记述有“伽马兽”或拥有“HERO”特征，则《抽1张卡》。",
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

    /// A card with [Gammamon] in its TEXT but not in its name. Buried, it must NOT lend the
    /// carrier that text (§4-23-2).
    static TEXT_CARD: CardDef = CardDef {
        number: "BT21-028", // Siriusmon — on the [Gammamon] text list, not named for it
        name: "Zzzmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    use super::*;

    // A carrier whose top card has the [Hero] trait → the gate is met.
    static HERO: CardDef = CardDef {
        number: "T-HERO",
        name: "Heromon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HERO],
        ..CardDef::EMPTY
    };
    // A plain carrier (no [Hero], no [Gammamon] text) → gate unmet.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking] + carrier has the [Hero] trait → draw 1.
    #[test]
    fn draws_when_carrier_has_hero_trait() {
        let reg = Registry::new(vec![&CARD, &HERO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-002", "T-HERO"])); // attacker, Gurimon buried
        g.players[0].deck = vec!["T-HERO".into(); 3];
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
            before + 1,
            "carrier with the [Hero] trait drew 1 when attacking"
        );
    }

    // The gate is the full predicate: a pure-Plainmon stack (no [Gammamon] text, no [Hero]) → no draw.
    #[test]
    fn no_draw_when_carrier_lacks_text_and_hero() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PLAIN", "T-PLAIN"]));
        assert!(
            !carrier_has_gammamon_text_or_hero(
                crate::CardBoard::test_full(&g, 0),
                &reg,
                crate::CardBoard::test_full(&g, 0).test_reference(1)
            ),
            "no [Gammamon] text and no [Hero] trait → gate unmet"
        );
    }
    /// §4-23-2: a Digimon's text is its TOP card's. Through the inherited box's real entry (an
    /// attack): the [Gammamon]-text card buried draws nothing, the same card on top draws 1.
    #[test]
    fn a_buried_text_card_is_not_the_digimons_text() {
        fn drew(stack: &[&str]) -> bool {
            let reg = Registry::new(vec![&CARD, &TEXT_CARD, &PLAIN]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, stack));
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
            e.committed().players[0].hand.len() > before
        }
        assert!(
            !drew(&["BT21-002", "BT21-028", "T-PLAIN"]),
            "buried only — that text belongs to the digivolution card"
        );
        assert!(
            drew(&["BT21-002", "T-PLAIN", "BT21-028"]),
            "the top prints it"
        );
    }
}
