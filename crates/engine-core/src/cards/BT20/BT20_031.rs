//! BT20-031 Liamon（ライアモン） — Digimon / Yellow·Black (DUAL) / Lv.4 / DP 5000 / play cost 4 / Champion /
//!   Vaccine / [Holy Beast]/[ACCEL].
//! Digivolve: Yellow Lv.3: Cost 3 / Black Lv.3: Cost 3 (the printed "Yellow/Black" cost-area
//!   requirement, §4-24 — two single-colour OR lines, NEVER one `&[Yellow,Black]` AND line).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[ACCEL] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it
//!     isn't deleted)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_031::DEBUFF_PICK;

/// `[On Play]`/`[When Digivolving]`: 1 opponent Digimon gets -3000 DP for the turn.
fn debuff_3000(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -3000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT20-031",
    name: "ライアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // DUAL printed "Yellow/Black Lv.3 cost 3" → two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[ACCEL] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["アクセル"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::ACCEL],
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
            "[On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.",
            "【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。",
            "【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。",
            "【登场时】【进化时】直到回合结束为止，对方1只数码宝贝的DP-3000。",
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
                run: |ctx| debuff_3000(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff_3000(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.3 source (the yellow OR line).
    static YEL3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yel3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_lines_are_single_colour_plus_accel_special() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines (no AND requirement)"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 3),
            "yellow Lv.3 cost-3 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3),
            "black Lv.3 cost-3 line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アクセル"] && r.cost == 2),
            "[Special] Lv.3 [ACCEL] cost-2 line"
        );
    }

    // [When Digivolving]: 1 opponent Digimon gets -3000 DP for the turn (6000 → 3000).
    #[test]
    fn when_digivolving_debuffs_opponent_3000() {
        let reg = Registry::new(vec![&CARD, &YEL3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y3"])); // a yellow Lv.3 source
        g.players[0].hand = vec!["BT20-031".into()];
        g.players[0].deck = vec!["T-Y3".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            3000,
            "6000 - 3000 = 3000 for the turn"
        );
    }

    // box0 [On Play] (same body as box1): 1 opponent Digimon gets -3000 DP for the turn.
    #[test]
    fn on_play_debuffs_opponent_3000() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-031".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            3000,
            "6000 - 3000 = 3000 for the turn"
        );
    }

    // Inherited ＜Barrier＞: Liamon buried under a winner grants ＜Barrier＞.
    #[test]
    fn inherited_grants_barrier() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-031", "T-OPP"])); // Liamon buried
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "inherited ＜Barrier＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
