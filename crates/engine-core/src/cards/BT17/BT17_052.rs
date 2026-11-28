//! BT17-052 Agumon（アグモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / digivolve Black 0 from Lv.2
//!   / Rookie / Virus / [Reptile]/[SoC].
//! Effect: [All Turns] [Once Per Turn] When one of your [Kosuke Kisakata] is played, ＜Draw 1＞
//!           and gain 1 memory.
//! Inherited: ＜Reboot＞ (This Digimon also unsuspends during your opponent's unsuspend phase.)
//! Security: (none)
//! Text override (Rule Changes ②, `docs/official-card-text-overrides.md`): the PRINT reads "gain 1
//! memory and ＜Draw 1＞"; official reordered the clause to fix the processing order (§15-1-2: a
//! single effect resolves in the ORDER WRITTEN, so the printed order IS the resolution order, not
//! typography), so the Effect above quotes the CURRENT text — `storage/cards.jsonl` still holds
//! the old print.

use crate::card_query::catalog::bt17_052 as query;
use crate::cards::prelude::*;

/// "[Kosuke Kisakata]" — a Tamer named so (alias-aware, §A7).
fn kosuke(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.matches_name(&query::NAME_EXACT_1)
}

fn on_kosuke_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            player, ref iid, ..
        } = play.receipt();
        // "one of YOUR [Kosuke Kisakata]" — the played Tamer is the controller's and named [Kosuke Kisakata].
        if player != ctx.controller {
            return false;
        }
        let is_kosuke = top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| kosuke(&d));
        if !is_kosuke {
            return false;
        }
        true
    })
}

fn on_kosuke_played(ctx: &Ctx) -> RunResult {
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
    number: "BT17-052",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::SOC],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When one of your [Kosuke Kisakata] is played, gain 1 memory and ＜Draw 1＞.",
            "【お互いのターン】[ターンに1回]自分の「象潟講介」が登場したとき、メモリー+1し、≪1ドロー≫。",
            "【雙方回合】［每回合1次］我方「象潟講介」登場時，記憶體+1、《1抽》。",
            "【双方的回合】[每回合1次]当我方的“象泻讲介”登场时，内存值+1，并《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1, // [Once Per Turn]
            condition: Some(EffectCondition::AtTrigger(on_kosuke_played_trigger)),
            run: |ctx| on_kosuke_played(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KOSUKE: CardDef = CardDef {
        number: "T-KOS",
        name: "象潟講介",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othertamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // inherited ＜Reboot＞: a buried Agumon grants ＜Reboot＞ to its carrier.
    #[test]
    fn inherited_grants_reboot() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-052", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "inherited ＜Reboot＞ granted to carrier"
        );
    }

    // [All Turns][OPT]: playing your [Kosuke Kisakata] → +1 memory and ＜Draw 1＞.
    #[test]
    fn kosuke_played_gains_memory_and_draws() {
        let reg = Registry::new(vec![&CARD, &KOSUKE, &OTHER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-052"])); // the live reactor
        g.players[0].hand = vec!["T-KOS".into()];
        g.players[0].deck = vec!["T-OTH".into(), "T-OTH".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        // Playing the Tamer from hand: memory 5 − 3 (Kosuke play cost) + 1 (effect) = 3.
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 3 + 1,
            "played Kosuke (cost 3) then +1 memory"
        );
        // Hand: −1 (Kosuke played) +1 (Draw 1) = same size as before.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "Draw 1 replaced the played Kosuke"
        );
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

    // A NON-[Kosuke Kisakata] Tamer play does NOT trigger.
    #[test]
    fn other_tamer_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &OTHER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-052"]));
        g.players[0].hand = vec!["T-OTH".into()];
        g.players[0].deck = vec!["T-OTH".into(), "T-OTH".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 2,
            "only the play cost (no +1 memory)"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before - 1,
            "no Draw 1 (played 1, drew 0)"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
