//! BT12-050 Stingmon（スティングモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion, Free, [Insectoid].
//! Digivolve: Green/Blue Lv.3: Cost 2.
//! [Effect] [Your Turn] When this Digimon would DNA digivolve into a blue Digimon card, gain 1 memory.
//! [Inherited] [Your Turn] While this Digimon has [Imperialdramon] in its name or the [Free] trait,
//!             it gains ＜Piercing＞.
//! [Security] (none)

use crate::card_query::catalog::bt12_050 as query;
use crate::cards::prelude::*;

/// "[Imperialdramon] in its name OR the [Free] trait" — the persistent gate (CARRIER top, static).
/// §2-3-2: [Free] is the attribute cell, which is a trait like the type cell — `base_traits` answers it.
fn imperialdramon_or_free(d: &impl CardTraits) -> bool {
    d.matches_name(&query::PRINTED_1)
        || crate::card_query::catalog::bt12_050::TRAIT_EXACT_1.matches(&d)
}

fn would_dna_into_blue(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::WouldDigivolve {
        iid,
        ref into,
        dna: true,
        ..
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid)
        || !ctx
            .registry
            .get(into)
            .is_some_and(|d| d.printed_colors().contains(&Color::Blue))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn inherited_piercing_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| imperialdramon_or_free(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-050",
    name: "スティングモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this Digimon would DNA digivolve into a blue Digimon card, gain 1 memory.",
            "【自分のターン】このデジモンが青のデジモンカードにジョグレス進化するとき、メモリー+1。",
            "【我方回合】此數碼寶貝合體進化成藍色數碼寶貝卡時，記憶體+1。",
            "【我方的回合】当此数码宝贝将要合步进化成蓝色数码宝贝卡牌时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WouldDigivolve,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_dna_into_blue(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_piercing_condition,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The blue Lv.4 DNA partner.
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A blue Lv.5 DNA result (blue Lv.4 + green Lv.4).
    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    // The inherited [Free] carrier (a Lv.5 whose top is [Free]) for the ＜Piercing＞ persistent.
    // §2-3-2: [Free] is the attribute cell — a trait like any other.
    static FREE_TOP: CardDef = CardDef {
        number: "T-FREE",
        name: "Freemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        attribute: Attribute::Free,
        ..CardDef::EMPTY
    };

    // effect[0]: DNA digivolving (green Stingmon + blue partner) into a blue result gains 1 memory.
    #[test]
    fn dna_into_blue_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &BLUE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // Stingmon (green Lv.4) + a blue Lv.4 partner as the two DNA materials.
        g.players[0].battle.push(inst(1, &["BT12-050"]));
        g.players[0].battle.push(inst(2, &["T-B4"]));
        g.players[0].hand = vec!["T-B5".into()];
        g.players[0].deck = vec!["T-B4".into(); 3]; // §8-1-3 draw source
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // +1 memory from the DNA-into-blue trigger (DNA cost 0; the §8-1-3 draw is separate).
        assert_eq!(
            crate::memory_from(c, 0),
            6,
            "gained 1 memory on DNA into a blue card"
        );
    }

    // inherited persistent: a [Free] carrier gains ＜Piercing＞ on your turn (off on the opponent's).
    #[test]
    fn inherited_grants_piercing_while_free_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &FREE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // A [Free] top over a buried Stingmon (inherited box live).
        g.players[0].battle.push(inst(1, &["BT12-050", "T-FREE"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Free] carrier gains ＜Piercing＞ on your turn"
        );
        g.turn = 1; // opponent's turn → the [Your Turn] persistent is off
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "off on the opponent's turn"
        );
    }
}
