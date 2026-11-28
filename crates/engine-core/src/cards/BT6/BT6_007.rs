//! BT6-007 Agumon（アグモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile], Vaccine.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [All Turns][Once Per Turn] When you play a Tamer with [Tai Kamiya] in its name, gain 1
//!         memory.
//! Inherited: [Your Turn] While this Digimon is [Agumon - Bond of Bravery], it gains ＜Security
//!            Attack +1＞. (This Digimon checks 1 additional security card.)
//! Security: (none)
//!
//! Q&A references: Q1402, Q1403.

use crate::card_query::catalog::bt6_007 as query;
use crate::cards::prelude::*;

fn on_tai_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            player, ref iid, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "when YOU play a Tamer"
        }
        if !top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_1))
        {
            return false;
        }
        true
    })
}

fn on_tai_tamer_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn inherited_bond_secatk_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-007",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns][Once Per Turn]",
            "【お互いのターン】［ターンに1回］",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns][Once Per Turn] When you play a Tamer with [Tai Kamiya] in its name, gain 1 memory.",
            "【お互いのターン】［ターンに1回］名称に「八神太一」を含む自分のテイマーが登場したとき、メモリーを+1する。",
            "【雙方回合】［每回合1次］我方名稱包含「八神太一」的馴獸師登場時，記憶體+1。",
            "【双方的回合】[每回合1次]当我方名称中包含“八神太一”的驯兽师登场时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(on_tai_tamer_played_trigger)),
            run: |ctx| on_tai_tamer_played(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_bond_secatk_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OTH",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.7 top named "Agumon - Bond of Bravery" — buries Agumon for the inherited box.
    static BOND: CardDef = CardDef {
        number: "T-BOND",
        name: "アグモン-勇気の絆-",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static OTHER_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn memory_p0(g: &Game) -> i32 {
        crate::memory_from(g, 0)
    }

    #[test]
    fn gains_memory_when_you_play_tai_kamiya() {
        let reg = Registry::new(vec![&CARD, &TAI, &OTHER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Deep on p0's side so paying the 3-cost Tamer (and gaining 1) never flips the turn — the
        // BT4-084 pattern. The +1 is then isolated by the no-Agumon control below.
        g.memory = 10;
        g.next_iid = 10; // bump past the pre-placed Agumon (iid 1) so the played Tamer gets a fresh iid
        g.players[0].battle.push(stack_of(1, &["BT6-007"]));
        g.players[0].hand = vec!["T-TAI".into()];
        let before = memory_p0(&g);
        let mut e = Engine::new(g, &reg);
        // Playing a Tamer costs memory; assert the +1 from BT6-007 lands on top of that swing by
        // checking the Tai-play with vs without the Agumon present is +1 apart — here just assert
        // memory increased by the (Tamer cost gain to opponent + our +1). Simpler: a 3-cost Tamer
        // moves memory by -3 to us, +1 from Agumon ⇒ net check the +1 via a no-Agumon control.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let with_agumon = memory_p0(e.committed());

        // Control: same play with NO Agumon on board (same deep-memory baseline).
        let reg2 = Registry::new(vec![&CARD, &TAI, &OTHER_TAMER]);
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 1;
        g2.memory = 10;
        g2.players[0].hand = vec!["T-TAI".into()];
        let mut e2 = Engine::new(g2, &reg2);
        assert_eq!(
            e2.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let without_agumon = memory_p0(e2.committed());
        assert_eq!(
            with_agumon,
            without_agumon + 1,
            "Agumon adds exactly +1 memory"
        );
        let _ = before;
    }

    #[test]
    fn no_memory_when_you_play_a_non_tai_tamer() {
        let reg = Registry::new(vec![&CARD, &TAI, &OTHER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT6-007"]));
        g.players[0].hand = vec!["T-OTH".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let with_agumon = memory_p0(e.committed());

        let reg2 = Registry::new(vec![&CARD, &TAI, &OTHER_TAMER]);
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 1;
        g2.players[0].hand = vec!["T-OTH".into()];
        let mut e2 = Engine::new(g2, &reg2);
        assert_eq!(
            e2.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            with_agumon,
            memory_p0(e2.committed()),
            "non-Tai Tamer ⇒ no extra memory"
        );
    }

    #[test]
    fn inherited_secatk_only_while_bond_top() {
        // Buried under Bond of Bravery on your turn ⇒ +1 security check.
        let reg = Registry::new(vec![&CARD, &BOND, &OTHER_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-007", "T-BOND"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "＜Security Attack +1＞ while top is Bond of Bravery",
        );

        // Buried under a different top ⇒ no grant.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.players[0]
            .battle
            .push(stack_of(1, &["BT6-007", "T-OTOP"]));
        assert!(!crate::has_keyword(
            &g2,
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }
}
