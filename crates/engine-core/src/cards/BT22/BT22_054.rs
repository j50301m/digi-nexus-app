//! BT22-054 Hagurumon（ハグルモン） — Digimon / Black·Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Machine][CS].
//! Digivolve: Black·Yellow Lv.2: Cost 1 (two single-colour OR lines, §4-24). [Special Digivolution
//!   Condition] [Digivolve] Lv.2 w/[CS] trait: Cost 0.
//! [Effect]
//!   [Your Turn] [Once Per Turn] When effects place Digimon cards with the [CS] trait in this Digimon's
//!     digivolution cards, 1 of your opponent's Digimon gets -3000 DP for the turn.
//! [Inherited]
//!   [Main] [Once Per Turn] By placing this [CS] trait Digimon's top stacked card as its bottom
//!     digivolution card, ＜Draw 1＞.
//! [Security] (none)
//! Q&A: Q4907 — after the inherited ＜CS-cycle＞ places the top card at the bottom, if THIS card becomes
//!   the new top, its own [Your Turn] reactor triggers. (DP 1000 per the official card page; the JSONL
//!   dump's `dp` is null for this card.)
//!
//! - effect[0] the [Your Turn][OPT] `When::WhenUnderPlaced` self-reactor (G1,): a [CS] Digimon
//!   placed under THIS Digimon → 1 opponent Digimon gets -3000 DP for the turn (mandatory pick of a
//!   single target; no-op if the opponent has no Digimon).
//! - effect[1] the inherited [Main][OPT] ＜CS-cycle＞ (G2/G3): shared `cs_cycle_draw`, gated by
//!   `cs_cycle_cond_cs`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_054::DP_PICK;

/// [Your Turn][OPT] `When::WhenUnderPlaced`: a [CS] Digimon placed under THIS Digimon → 1 opponent
/// Digimon gets -3000 DP for the turn.
fn cs_placed_debuff(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::UnderPlaced { placed, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !placed_digimon_has_trait(
        placed,
        ctx.registry,
        &[&crate::card_query::catalog::bt22_054::TRAIT_EXACT_1],
    ) {
        return Ok(Outcome::Nothing);
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing); // no target
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-054",
    name: "ハグルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[CS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターンに1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] By placing this [CS] trait Digimon's top stacked card as its bottom digivolution card, ＜Draw 1＞.",
                "【メイン】[ターンに1回]特徴に「CS」を持つこのデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置くことで、≪1ドロー≫。",
                "【主要】［每回合1次］將1張疊放在擁有「CS」特徵的此數碼寶貝最上面的卡片放置在此數碼寶貝的進化元下面，並《1抽》。",
                "【主要】[每回合1次]可将重叠在拥有“CS”特征的此数码宝贝最上方的1张卡牌置于此数码宝贝进化源最下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When effects place Digimon cards with the [CS] trait in this Digimon's digivolution cards, 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【自分のターン】[ターンに1回]このデジモンの進化元に特徴に「CS」を持つデジモンカードが効果で置かれたとき、ターン終了まで、相手のデジモン1体をDP-3000。",
                "【我方回合】［每回合1次］擁有「CS」特徵的數碼寶貝卡因效果放置在此數碼寶貝的進化元時，在回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【我方的回合】[每回合1次]当拥有“CS”特征的数码宝贝卡牌因效果被置于此数码宝贝的进化源中时，直到回合结束为止，对方1只数码宝贝的DP-3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| cs_placed_debuff(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(|argument_0| {
                    cs_cycle_cond_cs(
                        argument_0,
                        &crate::card_query::catalog::bt22_054::TRAIT_EXACT_1,
                    )
                })),
                stages: &CS_CYCLE_DRAW_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS_DIGI: CardDef = CardDef {
        number: "T-CSD",
        name: "CSDigi",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: 0,
                            host: ctx.game.test_reference(1),
                            indices: vec![0],
                            below_top: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"CS")
        );
        assert_eq!(CARD.dp, 1000);
    }

    // G1 reactor: a [CS] Digimon placed under Hagurumon → an opponent Digimon gets -3000 DP.
    #[test]
    fn cs_place_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &OPP, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-054"])); // Hagurumon (host / reactor)
        g.players[0].battle.push(inst(2, &["T-PLC"]));
        g.players[1].battle.push(inst(10, &["T-OPP"])); // opponent's 4000-DP Digimon
        g.players[0].trash = vec!["T-CSD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // 4000 - 3000 = 1000 (still alive, not deleted).
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10);
        assert!(opp.is_some(), "opponent Digimon still alive at 1000 DP");
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "-3000 DP applied for the turn"
        );
    }

    // G2/G3 inherited [Main] ＜CS-cycle＞: activate it → top→bottom + ＜Draw 1＞.
    #[test]
    fn inherited_cs_cycle_draws() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-054", "T-CSD"]));
        g.players[0].deck = vec!["T-CSD".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the CS-cycle gate
        }
        let c = e.committed();
        let stack = &c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host")
            .stack();
        assert_eq!(
            stack.first().map(String::as_str),
            Some("T-CSD"),
            "old top moved to bottom"
        );
        assert_eq!(
            stack.last().map(String::as_str),
            Some("BT22-054"),
            "Hagurumon is the new top"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "＜Draw 1＞ from the CS-cycle"
        );
    }
}
