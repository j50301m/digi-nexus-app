//! EX5-032 LoaderLeomon（ローダーレオモン） — Digimon / Yellow·Green / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Machine].
//! Digivolve: Yellow·Green Lv.4: Cost 4 (§4-24 dump row `["yellow","green"]` = TWO single-colour OR
//!   lines). [Special Digivolution Condition] [Digivolve] Lv.4 w/[Leomon] in name: Cost 3.
//! [Effect]
//!   ＜Fortitude＞ (When this Digimon with digivolution cards is deleted, play this card without
//!     paying the cost.)
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP until the end of their
//!     turn.
//! [Inherited]
//!   [Opponent's Turn] While this Digimon has [Leomon] in its name, it gains ＜Blocker＞.
//! [Security] (none)

use crate::card_query::catalog::ex5_032 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_032::DEBUFF_PICK;

/// `[On Play]`/`[When Digivolving]`: 1 opponent Digimon gets -3000 DP until the end of their turn.
fn debuff_one_opponent(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -3000,
            duration: until_their_turn_end(ctx),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// Inherited `[Opponent's Turn]`: while the HOST (`self_iid` for `Scope::This`) has [Leomon] in its
/// name, it gains ＜Blocker＞.
fn host_leomon_blocker_condition(pctx: &PersistentCtx) -> bool {
    let Some(inst) = pctx.this_instance() else {
        return false;
    };
    top_card_def(pctx.game, pctx.registry, inst.iid())
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-032",
    name: "ローダーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Yellow·Green Lv.4 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Leomon] in name: Cost 3 (name-CONTAINS, §2-3-1-3).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("レオモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Fortitude],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] 1 of your opponent's Digimon gets -3000 DP until the end of their turn.",
            "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体をDP-3000。",
            "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-3000。",
            "【登场时】【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-3000。",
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
                run: |ctx| debuff_one_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_one_opponent(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: host_leomon_blocker_condition,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A host whose name contains [Leomon] (carries the inherited box).
    static LEO_HOST: CardDef = CardDef {
        number: "T-LEO",
        name: "グラップレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A host whose name does NOT contain [Leomon].
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(4) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(4) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("レオモン") && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Fortitude));
    }

    // [On Play]: 1 opponent Digimon gets -3000 DP.
    #[test]
    fn on_play_debuffs_one_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX5-032".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            4000,
            "7000 − 3000 debuff"
        );
    }

    // A Yellow Lv.4 body with no [Leomon] in its name: it matches ONLY the printed Yellow Lv.4
    // line, so the digivolve asks no line-choice question of its own.
    static SRC_LV4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): the same -3000 DP debuff off a real digivolution.
    #[test]
    fn when_digivolving_debuffs_one_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE, &SRC_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y4"]));
        g.players[0].hand = vec!["EX5-032".into()];
        g.players[0].deck = vec!["T-Y4".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000 - 3000,
            "the opponent Digimon took -3000 DP"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 4,
            "the Yellow Lv.4 line cost 4"
        );
    }

    // Inherited [Opponent's Turn]: a [Leomon]-named HOST carrying LoaderLeomon gains ＜Blocker＞ on the
    // opponent's turn; a non-[Leomon] host does NOT. Revert-proof: the closure gates on the host name.
    #[test]
    fn inherited_grants_blocker_to_leomon_host_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &LEO_HOST, &PLAIN_HOST]);
        let mut g = Game::new();
        g.next_iid = 30;
        // p0 controls both hosts (LoaderLeomon buried under each); it is p1's (opponent's) turn.
        g.players[0].battle.push(inst(1, &["EX5-032", "T-LEO"])); // host name contains "Leomon"
        g.players[0].battle.push(inst(2, &["EX5-032", "T-PLN"])); // host name has no "Leomon"
        g.turn = 1; // [Opponent's Turn] for p0
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "[Leomon] host gains ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "non-[Leomon] host does not"
        );
        // On p0's OWN turn the [Opponent's Turn] grant is closed.
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no ＜Blocker＞ on your own turn"
        );
    }
}
