//! BT13-054 Lilamon（ライラモン） — Green Digimon / Lv.5 / DP 7000 / play 7 / digivolve: Green Lv.4 cost 3.
//! Traits: Fairy · Form Ultimate · Attribute Data.
//! [Effect] [When Digivolving] You may play 1 [Yoshino Fujieda] from your hand without paying the cost.
//! [Inherited] [Your Turn] While your opponent has a suspended Digimon, this Digimon gains
//!   ＜Security Attack +1＞.
//! [Security] (none)
//! Q&A: none. The inherited box is a conditional keyword grant on the CARRIER (gated to the carrier's
//!   opponent having a suspended Digimon).

use crate::card_query::catalog::bt13_054 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_054::PLAY_YOSHINO_GATE;

fn yoshino(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    // "you may play 1 [Yoshino Fujieda] from your hand for free" — gated optional play-from-hand.
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], yoshino, &PLAY_YOSHINO_GATE)
}

/// Inherited `[Your Turn]` ＜Security Attack +1＞ grant on the CARRIER while the carrier's controller's
/// OPPONENT has a suspended Digimon. A static instance read (no recompute).
fn sec_attack_if_opp_suspended_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.battle(opp).any(|i| {
        i.suspended()
            && top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| d.is_digimon())
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT13-054",
    name: "ライラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may play 1 [Yoshino Fujieda] from your hand without paying the cost.",
            "【進化時】自分の手札から、「藤枝淑乃」1枚をコストを支払わずに登場できる。",
            "【進化時】從我方手牌中，1張「藤枝淑乃」不需耗費消耗值即可登場。",
            "【进化时】可以从我方的手牌中，不支付费用登场1张“藤枝淑乃”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: sec_attack_if_opp_suspended_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static YOSHINO: CardDef = CardDef {
        number: "T-YOSH",
        name: "藤枝淑乃",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: digivolve a Lv.4 green into Lilamon, then play a hand [Yoshino Fujieda] free.
    #[test]
    fn when_digivolving_plays_yoshino_free() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &YOSHINO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-G4"], false)); // the digivolve source
        g.players[0].hand = vec!["BT13-054".into(), "T-YOSH".into()];
        g.players[0].deck = vec!["T-G4".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-YOSH")),
            "Yoshino played for free"
        );
    }

    // Inherited [Your Turn]: while the opponent has a suspended Digimon, the carrier gains ＜Sec.A+1＞.
    #[test]
    fn inherited_sec_attack_when_opp_suspended() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        // Lilamon buried under a carrier → its inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT13-054", "T-CAR"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended opponent Digimon
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "carrier gains ＜Security Attack +1＞ (opp has a suspended Digimon)"
        );
        // No suspended opponent → no grant.
        g.players[1].battle[0].suspended = false;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "no grant when the opponent has no suspended Digimon"
        );
    }
}
