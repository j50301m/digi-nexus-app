//! EX11-037 Espimon（エスピモン） — Digimon / Black·Blue / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Cyborg]/[LIBERATOR].
//! Number: EX11-037 · Name: Espimon · Card Type: Digimon · Colours: Black·Blue · Level: 3 · DP: 1000 ·
//!   Cost: 3 · Attribute: Virus · Form: Rookie · Traits: [Cyborg]/[LIBERATOR].
//! Digivolve: Black·Blue Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Kapurimon]: Cost 0.
//! [Effect]
//!   [When Moving] [On Play] Flip your opponent's top face-down security card face up. If this effect
//!     didn't flip, ＜Draw 1＞ and gain 1 memory.
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//!
//! Q&A references: Q5861, Q5862, Q5863, Q5864.

use crate::cards::prelude::*;

/// `[When Moving]`/`[On Play]`: flip the opponent's top face-down security face up; if there was no
/// face-down security card to flip, ＜Draw 1＞ and gain 1 memory instead.
fn flip_or_draw(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::FlipSecurityFaceUp { player: opp }],
        move |ctx, applied| {
            if applied.took_effect(0) {
                Ok(Outcome::Nothing)
            } else {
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
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-037",
    name: "エスピモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Black, Blue]).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Kapurimon]: Cost 0 — a bare-bracket name = EXACT.
        DigivolveReq {
            cost: 0,
            name_exact: Some("カプリモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Moving] [On Play]",
            "【移動時】【登場時】",
            "【移動時】【登場時】",
            "【移动时】【登场时】",
        )),
        text: PromptText::new(
            "[When Moving] [On Play] Flip your opponent's top face-down security card face up. If this effect didn't flip, ＜Draw 1＞ and gain 1 memory.",
            "【移動時】【登場時】相手の裏向きのセキュリティを上から1枚表向きにする。この効果で表向きにならなかったなら、≪1ドロー≫し、メモリー+1。",
            "【移動時】【登場時】從對方背面朝上的安全區最上面將1張卡片翻成正面朝上。若以此效果沒有翻成正面朝上，《1抽》、記憶體+1。",
            "【移动时】【登场时】将对方安防区最上方1张正面朝下的卡牌变为正面朝上。若通过此效果没有将卡牌变为正面朝上，则《抽1张卡》，且内存值+1。",
        ),
    }],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| flip_or_draw(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| flip_or_draw(ctx),
            },
        ),
    ],
    // inherited ＜Jamming＞: a `Scope::This`, `ActiveAt::Inherited` persistent keyword grant.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    #[test]
    fn dual_colour_and_sdc() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND-colour line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("カプリモン") && r.cost == 0)
        );
    }

    // [When Moving] (effect index 0): the §6-4 breeding→battle move runs the same body — the
    // opponent's top face-down security card is flipped face up.
    #[test]
    fn when_moving_flips_opponent_top_security() {
        let reg = Registry::new(vec![&CARD, &SEC, &FILLER]);
        let mut g = base();
        g.phase = Phase::Breeding;
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].breeding.push(inst(7, &["EX11-037"]));
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[Answer::Number(1)]);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7),
            "Espimon moved into the battle area"
        );
        assert!(
            c.players[1].security.first().is_some_and(|s| s.faceup),
            "the opponent's top face-down security card was flipped face up"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "the flip happened, so the ＜Draw 1＞ branch did not"
        );
        assert_eq!(c.memory, 6, "…and no memory was gained either");
    }

    // [On Play] with a face-down opponent security card → flip it face up (no draw/memory).
    #[test]
    fn on_play_flips_opponent_top_security() {
        let reg = Registry::new(vec![&CARD, &SEC, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-037".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let hand_before = g.players[0].hand.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].security.first().is_some_and(|s| s.faceup),
            "the opponent's top face-down security was flipped face up"
        );
        // hand shrank by 1 (Espimon played), not grew — the draw branch did NOT fire.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before - 1,
            "no extra draw when it flipped"
        );
        assert_eq!(
            c.memory,
            mem_before - 3,
            "only the play cost 3 changed memory (no +1 gain)"
        );
    }

    // [On Play] with NO face-down opponent security (empty stack) → ＜Draw 1＞ + gain 1 memory.
    #[test]
    fn on_play_draws_and_gains_memory_when_nothing_to_flip() {
        let reg = Registry::new(vec![&CARD, &SEC, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-037".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![]; // nothing to flip
        let hand_before = g.players[0].hand.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // Espimon played (-1) + drew 1 (+1) = net same as before.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "played Espimon then drew 1 → net unchanged"
        );
        assert_eq!(
            c.memory,
            mem_before - 3 + 1,
            "play cost 3 then gain 1 memory"
        );
    }

    // An all-face-up opponent security stack has nothing face-DOWN to flip → the draw/memory branch.
    #[test]
    fn on_play_draws_when_all_security_face_up() {
        let reg = Registry::new(vec![&CARD, &SEC, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-037".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::up("T-SEC".into())]; // already face up
        let hand_before = g.players[0].hand.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "drew 1 (nothing face-down to flip)"
        );
        assert_eq!(c.memory, mem_before - 3 + 1, "gained 1 memory");
    }

    // inherited ＜Jamming＞ lives on the carrier while Espimon is a digivolution card.
    #[test]
    fn inherited_grants_jamming() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-037", "T-HOST"])); // Espimon buried
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "inherited ＜Jamming＞ to the carrier"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
