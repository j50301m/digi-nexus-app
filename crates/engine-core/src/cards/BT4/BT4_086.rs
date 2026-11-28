//! BT4-086 Cerberusmon: Werewolf Mode（ケルベロモン：人狼モード） — Purple Digimon, Lv.5, DP 9000, play cost 9, Ultimate,
//! [Wizard], Vaccine.
//! Digivolve: cost 3 from a Lv.4 Purple.
//! Effect: ＜Rush＞ (This Digimon can attack the turn it comes into play.)
//!         [On Play] You may delete 1 of your [Cerberusmon] to gain 9 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1231.

use crate::card_query::catalog::bt4_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_086::DELETE_GATE;
use crate::decision::prompt::catalog::bt4_086::DELETE_PICK;

const ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DELETE_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            // OWN field Digimon whose top card is EXACTLY "Cerberusmon" (not "Cerberusmon: Werewolf Mode").
            let cands: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    top_card_def(ctx.game, ctx.registry, iid)
                        .is_some_and(|d| d.matches_name(&query::NAME_EXACT_CERBERUSMON))
                })
                .collect();
            if cands.is_empty() {
                return Vec::new();
            }
            cands
        },
        prompt: &DELETE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 9,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT4-086",
    name: "ケルベロモン：人狼モード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(9),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::WIZARD],
    properties: &[Property::Rush],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] You may delete 1 of your [Cerberusmon] to gain 9 memory.",
            "【登場時】自分の「ケルベロモン」1体を消滅させることで、メモリーを+9する。",
            "【登場時】消滅我方1隻「沙路比獸」，記憶體+9。",
            "【登场时】可消灭我方的1只“刻耳柏洛兽”，并使内存值+9。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The exact-named [Cerberusmon] (BT4-083 shape — a different card the [On Play] CAN delete).
    static CERBERUS: CardDef = CardDef {
        number: "T-CERB",
        name: "ケルベロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: with a [Cerberusmon] on the field, delete it and gain 9.
    #[test]
    fn on_play_deletes_cerberusmon_for_nine_memory() {
        let reg = Registry::new(vec![&CARD, &CERBERUS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9; // enough to play the cost-9 Werewolf Mode
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-CERB"])); // an exact [Cerberusmon]
        g.players[0].hand = vec!["BT4-086".into()];
        let mut e = Engine::new(g, &reg);
        // Play: pay 9 (memory 9 → 0), then [On Play] gate + pick.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // gate yes
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // delete iid 1
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Cerberusmon deleted"
        );
        assert_eq!(c.memory, 9, "paid 9 to play, gained 9 back");
    }

    // Q1231/1232: a board with NO exact [Cerberusmon] (only the Werewolf Mode itself) offers
    // nothing — `name_is` must not match "Cerberusmon: Werewolf Mode".
    #[test]
    fn on_play_cannot_delete_self_or_other_werewolf_mode() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        // Another Werewolf Mode already on the field — NOT a valid target (different from
        // "Cerberusmon").
        g.players[0].battle.push(stack_of(1, &["BT4-086"]));
        g.players[0].hand = vec!["BT4-086".into()];
        let mut e = Engine::new(g, &reg);
        // No exact [Cerberusmon] candidate → the [On Play] clause is skipped entirely (no gate).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].battle.len(), 2, "both Werewolf Modes remain");
        assert_eq!(c.memory, 0, "no 9-memory gain — nothing to delete");
    }
}
