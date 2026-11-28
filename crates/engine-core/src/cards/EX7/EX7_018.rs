//! EX7-018 Gekomon（ゲコモン） — Blue Digimon, Lv.4, DP 4000, play cost 4, Champion, Virus, [Amphibian]/[NSp].
//! Digivolve: Blue Lv.3: Cost 2.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[NSp] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] ＜Draw 1＞ (Draw 1 card from your deck.)
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)

use crate::cards::prelude::*;

/// `[On Play]`/`[When Digivolving]`: ＜Draw 1＞.
fn draw_one(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-018",
    name: "ゲコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[NSp] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AMPHIBIAN, crate::TypeTrait::NSP],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] ＜Draw 1＞ (Draw 1 card from your deck.)",
            "【登場時】【進化時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
            "【登場時】【進化時】《1抽》（從我方的卡組中抽取1張卡片）",
            "【登场时】【进化时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one(ctx),
            },
        ),
    ],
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

    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolving into Gekomon draws 1.
    #[test]
    fn when_digivolving_draws_one() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].hand = vec!["EX7-018".into()];
        g.players[0].deck = vec!["T-B3".into(), "T-B3".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // Net hand change: −1 (the Gekomon source leaves hand) + 1 (§8-1-3 digivolve rule draw) + 1
        // (this box's ＜Draw 1＞) = +1. Removing the box drops it to `before` → revert-sensitive.
        assert_eq!(
            c.players[0].hand.len(),
            before + 1,
            "＜Draw 1＞ on digivolve (atop the §8-1-3 draw)"
        );
    }

    // Box coverage: effect[0] `[On Play]` — the separate box with the same ＜Draw 1＞ body.
    #[test]
    fn on_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX7-018".into()];
        g.players[0].deck = vec!["T-B3".into(), "T-B3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "＜Draw 1＞ took a card off the deck"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-B3".to_string()],
            "the drawn card replaced the played Gekomon in hand"
        );
        assert_eq!(c.memory, 6 - 4, "the play cost was paid");
    }

    // Inherited ＜Jamming＞ grants to the host (all turns); Gekomon's own top has NO Jamming.
    #[test]
    fn inherited_jamming_grants_to_host() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX7-018", "T-HOST"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "the host gains inherited ＜Jamming＞ from the buried Gekomon"
        );
        // As the TOP card, Gekomon has no ＜Jamming＞ (inherited only).
        g.players[0].battle[0] = inst(2, &["EX7-018"]);
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Jamming),
            "＜Jamming＞ is inherited only — not on Gekomon's own top"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
