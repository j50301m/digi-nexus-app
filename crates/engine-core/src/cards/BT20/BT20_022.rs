//! BT20-022 Crabmon (X Antibody)（ガニモンX抗体） — Digimon / Blue / Lv.3 / DP 2000 / play 4 / Rookie / Data /
//!   [Crustacean]/[X Antibody].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] [Crabmon]: Cost 0
//!         [On Play] [When Digivolving] 1 of your Digimon can't be deleted in battle until the end of
//!           your opponent's turn.
//! Inherited: [When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, ＜Draw 1＞.
//! Security: (none)
//!
//! - digivolve: printed Blue-Lv.2 cost-0 line PLUS the X-Antibody special name-line
//!   `[Digivolve] [Crabmon]: Cost 0` (`name_exact: "ガニモン"`). The X-Antibody trait is the
//!   English `"X-Antibody"`; the name is the Japanese 「ガニモンX抗体」 — a trait never answers a
//!   name read.
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (one body): choose 1 of YOUR Digimon → grant it
//!   `Immunity::DeletionInBattle` (BT14-028 idiom) until the END OF THE OPPONENT's turn
//!   (`until_their_turn_end` — fires on your turn ⇒ `UntilNextTurn`, surviving into the opponent's
//!   turn). A mandatory pick (no "you may"); the carrier itself is always a candidate, so non-empty.
//! - inherited `[When Attacking][Once Per Turn]`: hand ≤ 7 gates ＜Draw 1＞ (ST21-03 / BT17-022 idiom);
//!   over 7 the run is a no-op so the §15-14-1 once-per-turn key is NOT spent.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_022::IMMUNE_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let dur = until_their_turn_end(ctx);
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &IMMUNE_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![target],
        immunity: Immunity::DeletionInBattle,
        duration: dur,
    }]))
}

/// inherited `[When Attacking][Once Per Turn]`: hand ≤ 7 → ＜Draw 1＞ (else no activation, OPT key kept).
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let hand = ctx.game.hand_len(ctx.controller);
    if hand > 7 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-022",
    name: "ガニモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ガニモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CRUSTACEAN, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【アタック時】[ターンに1回]自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
        EffectText {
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
                "[On Play] [When Digivolving] 1 of your Digimon can't be deleted in battle until the end of your opponent's turn.",
                "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体はバトルで消滅しない。",
                "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝不會在對戰中消滅。",
                "【登场时】【进化时】直到对方的回合结束为止，我方的1只数码宝贝不会因战斗而被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CRABMON: CardDef = CardDef {
        number: "T-CRAB",
        name: "ガニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve a Crabmon into Crabmon X (special name line, cost 0) → grant a
    // chosen ally battle-deletion immunity until the opponent's turn ends.
    #[test]
    fn when_digivolving_grants_battle_immunity() {
        let reg = Registry::new(vec![&CARD, &CRABMON, &ALLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-CRAB"])); // the digivolve source (Crabmon)
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // the immunity target
        g.players[0].hand = vec!["BT20-022".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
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
                // Crabmon source matches BOTH the printed Blue-Lv.2 line and the name_exact line → pick 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "the chosen ally can't be deleted in battle"
        );
    }

    // box0 [On Play] (same body as box1 [When Digivolving]): grant a chosen ally battle-deletion
    // immunity until the opponent's turn ends.
    #[test]
    fn on_play_grants_battle_immunity() {
        let reg = Registry::new(vec![&CARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // the immunity target
        g.players[0].hand = vec!["BT20-022".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 2)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "the chosen ally can't be deleted in battle"
        );
    }

    // Inherited [When Attacking][OPT]: hand ≤ 7 → ＜Draw 1＞.
    #[test]
    fn inherited_draws_with_seven_or_fewer_in_hand() {
        let reg = Registry::new(vec![&CARD, &CRABMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Crabmon X buried (inherited live) over a Crabmon.
        g.players[0].battle.push(inst(1, &["BT20-022", "T-CRAB"]));
        g.players[0].hand = vec!["T-FILL".into(); 7]; // exactly 7 → draws
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(e.committed().players[0].hand.len(), 8, "7 in hand ⇒ drew 1");
    }

    // Inherited gate: 8 in hand → no draw, the OPT key is not spent.
    #[test]
    fn inherited_no_draw_with_eight_in_hand() {
        let reg = Registry::new(vec![&CARD, &CRABMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-022", "T-CRAB"]));
        g.players[0].hand = vec!["T-FILL".into(); 8];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            8,
            "8 in hand ⇒ no draw"
        );
    }
}
