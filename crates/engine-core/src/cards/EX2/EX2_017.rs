//! EX2-017 Leomon（レオモン） — Digimon / Blue / Lv.4 / DP 4000 / play 6 /
//!   digivolve Blue 2 from Lv.3 / Champion / Vaccine / [Beastkin].
//! [Effect]
//!   [Opponent's Turn] While you have a Tamer in play, this Digimon gains ＜Blocker＞. (When an
//!     opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it
//!     instead.)
//!   [On Deletion] ＜Draw 1＞ and gain 2 memory. (Draw 1 card from your deck.)
//! [Inherited] (none)
//! [Security] (none)
//! Text override (Rule Changes ②, `docs/official-card-text-overrides.md`): the PRINT reads "gain 2
//! memory and ＜Draw 1＞"; official reordered the clause to fix the processing order (§15-1-2: a
//! single effect resolves in the ORDER WRITTEN, so the printed order IS the resolution order, not
//! typography), so the Effect above quotes the CURRENT text — `storage/cards.jsonl` still holds
//! the old print.

use crate::cards::prelude::*;

/// "While you have a Tamer in play" — any battle-area top card that is a Tamer.
fn tamer_grants_blocker_condition(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| d.is_tamer())
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-017",
    name: "レオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Gain 2 memory and ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【消滅時】メモリー+2し、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【消滅時】記憶體+2，並《1抽》（從我方的卡組中抽取1張卡片）。",
            "【消灭时】内存值+2，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: tamer_grants_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn] + a Tamer in play → Leomon has ＜Blocker＞; without a Tamer it does not;
    // on your own turn it does not (regardless of the Tamer).
    #[test]
    fn conditional_blocker_on_opponent_turn_with_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.turn = 1; // controller (p0) is defending — opponent's turn
        g.players[0].battle.push(inst(1, &["EX2-017"]));
        // No Tamer yet.
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Blocker));
        // Add a Tamer → gains Blocker.
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
        // Own turn → [Opponent's Turn] grant inactive.
        g.turn = 0;
        assert!(!crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [On Deletion]: gain 2 memory and draw 1 when Leomon is deleted (lost a battle).
    #[test]
    fn on_deletion_gains_memory_and_draws() {
        let reg = Registry::new(vec![&CARD, &ATK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 20;
        // Leomon (4000) attacks a bigger blocker-less foe and loses → deleted.
        g.players[0].battle.push(inst(1, &["EX2-017"]));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"])); // 6000, suspended target
        g.players[1].battle[0].suspended = true;
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Leomon deleted"
        );
        assert_eq!(crate::memory_from(c, 0), 2, "gained 2 memory");
        assert_eq!(c.players[0].hand.len(), hand_before + 1, "drew 1");
        // Rule Changes ② reordered the printed clause to "＜Draw 1＞ and gain N memory"
        // to fix the processing order. §15-1-2 ("a single effect resolves in the ORDER WRITTEN")
        // is why that is a rules change and not typography; the event stream is the one surface
        // that shows the order today, so that is where it is asserted.
        assert_eq!(
            common::draw_memory_order(&e),
            ["draw", "memory"],
            "＜Draw 1＞ resolves before the memory gain"
        );
    }
}
