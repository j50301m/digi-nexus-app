//! BT8-028 CaptainHookmon（キャプテンフックモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Marine Man],
//! Vaccine.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [All Turns] When your opponent plays a level 5 or higher Digimon, ＜Draw 1＞ and gain
//!         1 memory. (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: (none)
//! Text override (Rule Changes ②, `docs/official-card-text-overrides.md`): the PRINT reads "gain 1
//! memory and ＜Draw 1＞"; official reordered the clause to fix the processing order (§15-1-2: a
//! single effect resolves in the ORDER WRITTEN, so the printed order IS the resolution order, not
//! typography), so the Effect above quotes the CURRENT text — `storage/cards.jsonl` still holds
//! the old print.
//!
//! References: Q1717, Q1718.

use crate::cards::prelude::*;

fn on_opponent_plays_level5_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "When your OPPONENT plays …" — only the opponent's play (not your own).
        if player == ctx.controller {
            return false;
        }
        // "a level 5 or higher Digimon" — read off the just-played instance's top card (0/unknown fails).
        // Ruling 57 invariant A (§2-9-2 / Q2807): a level-LESS Digimon is not "level 5 or higher"
        // (nor level 0) — `None` fails the gate, as does an instance/level that can't be found.
        if !top_level(ctx.game, ctx.registry, iid.clone()).matches(|l| l >= 5) {
            return false;
        }
        true
    })
}

fn on_opponent_plays_level5(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-028",
    name: "キャプテンフックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    form: Form::Ultimate,
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::MARINE_MAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When your opponent plays a level 5 or higher Digimon, gain 1 memory and ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【お互いのターン】Lv.5以上の相手のデジモンが登場したとき、メモリー+1し、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【雙方回合】對方Lv.5以上的數碼寶貝登場時，記憶體+1，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【双方的回合】当对方Lv.5或更高等级的数码宝贝登场时，内存值+1，并《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(on_opponent_plays_level5_trigger)),
            run: |ctx| on_opponent_plays_level5(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(0), // 0-cost so the play needs no memory
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn opponent_playing_level5_gains_memory_and_draws() {
        // On p1's turn p1 plays a Lv.5 Digimon; CaptainHookmon (on p0) gains 1 memory + draws 1.
        let reg = Registry::new(vec![&CARD, &BLUE4, &LV5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // memory on p1's side
        g.next_iid = 2; // iid 1 is CaptainHookmon; the played card needs a fresh iid
        g.players[0].battle.push(stack_of(1, &["BT8-028"]));
        g.players[0].deck = vec!["T-B4".into()]; // ＜Draw 1＞ source
        g.players[1].hand = vec!["T-L5".into()];
        let p0_hand_before = 0;
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            1,
            "p0 gained 1 memory"
        );
        assert_eq!(c.players[0].hand.len(), p0_hand_before + 1, "p0 drew 1");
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

    #[test]
    fn opponent_playing_level4_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &LV4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 2;
        g.players[0].battle.push(stack_of(1, &["BT8-028"]));
        g.players[0].deck = vec!["T-B4".into()];
        g.players[1].hand = vec!["T-L4".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before,
            "no memory gain on a Lv.4 play"
        );
        assert!(c.players[0].hand.is_empty(), "no draw on a Lv.4 play");
    }

    #[test]
    fn your_own_level5_play_does_nothing() {
        // "your OPPONENT plays" — the controller playing a Lv.5 themselves does NOT trigger.
        let reg = Registry::new(vec![&CARD, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 2;
        g.players[0].battle.push(stack_of(1, &["BT8-028"]));
        g.players[0].deck = vec!["T-L5".into()];
        g.players[0].hand = vec!["T-L5".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // Only the play cost (0) moved memory; no +1 from the box (own play).
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            mem_before,
            "own Lv.5 play does not trigger"
        );
    }

    #[test]
    fn opponent_digivolving_to_level5_does_not_trigger() {
        // Q1717: a digivolution is NOT a play ⇒ no AnyPlayed ⇒ no trigger.
        static LV4D: CardDef = CardDef {
            number: "T-L4D",
            name: "Fourdmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static LV5D: CardDef = CardDef {
            number: "T-L5D",
            name: "Fivedmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(6),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(4),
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
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV4D, &LV5D]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 3;
        g.players[0].battle.push(stack_of(1, &["BT8-028"]));
        g.players[1].battle.push(stack_of(2, &["T-L4D"])); // a Lv.4 base to digivolve
        g.players[1].hand = vec!["T-L5D".into()];
        g.players[1].deck = vec!["T-L4D".into()]; // §8-1-3 digivolve draw
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            mem_before,
            "a digivolve is not a play (Q1717)"
        );
    }
}
