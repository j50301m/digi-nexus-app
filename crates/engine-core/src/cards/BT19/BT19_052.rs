//! BT19-052 Vespamon（ヴェスパモン） — Green/Black Digimon / Lv.5 / DP 8000 / play 8 /
//!   digivolve Green/Black 4 from Lv.4 / Ultimate / Virus / [Cyborg]/[X Antibody]/[Royal Base]/[LIBERATOR].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Royal Base] trait: Cost 3
//!         {Security} [Opponent's Turn] All of your [Royal Base] trait Digimon gain ＜Blocker＞.
//!         [On Play] [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 2 or
//!           less. For each of your face-up security cards, add 2 to this effect's play cost maximum.
//!         (Rule) Trait: Has [Insectoid] Type.
//! Inherited: [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle,
//!           trash their top security card.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_052::DELETE_PROMPT;

/// "[Royal Base] trait" — the security-zone ＜Blocker＞ grant pool predicate (rule-trait aware).
fn is_royal_base(d: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt19_052::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon with play cost ≤ (2 + 2 × face-up sec).
fn delete_low_cost(ctx: &Ctx) -> RunResult {
    // base 2 + 2 per face-up security card (§13-1 — the controller's own security).
    let faceup = ctx.game.security_face_up(ctx.controller).count() as i32;
    let cap = 2 + 2 * faceup;
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(cap),
        false,
        &DELETE_PROMPT,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

/// inherited `[All Turns][Once Per Turn]`: on a §14 battle win, trash the opponent's top security.
fn battle_win_trash_security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-052",
    name: "ヴェスパモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Royal Base] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::LIBERATOR,
    ],
    // (Rule) Trait: Has [Insectoid] Type.
    rule_traits: &["昆虫型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 2 or less. For each of your face-up security cards, add 2 to this effect's play cost maximum.",
                "【登場時】【進化時】登場コスト2以下の相手のデジモン1体を消滅させる。自分の表向きのセキュリティ1枚ごとに、この効果の登場コスト上限+2。",
                "【登場時】【進化時】消滅對方1隻登場消耗值2以下的數碼寶貝。我方安全區每有1張正面朝上的卡片，此效果的登場消耗值上限+2。",
                "【登场时】【进化时】消灭对方1只登场费用不高于2的数码宝贝。我方每持有1张正面朝上的安防卡牌，此效果的登场费用上限+2。",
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
                run: |ctx| delete_low_cost(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_low_cost(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| battle_win_trash_security(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(is_royal_base),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "フォージビーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static ROYAL_BASE: CardDef = CardDef {
        number: "T-RB",
        name: "Rbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4), // ≤ 2 only when 1+ face-up security widens the cap
        ..CardDef::EMPTY
    };
    static SECMON: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: with 1 face-up security card the cap is 2 + 2×1 = 4, so a cost-4 opponent
    // becomes deletable (it would NOT fit the base cap of 2). Revert-proof for the face-up scaling.
    #[test]
    fn digivolving_deletes_within_faceup_scaled_cap() {
        let reg = Registry::new(vec![&CARD, &SRC4, &CHEAP, &SECMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // [Royal Base] Lv.4 source (cost-3 special line)
        g.players[0].hand = vec!["BT19-052".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        g.players[0].security = vec![SecCard::up("T-SEC".into())]; // 1 face-up sec → cap = 4
        g.players[1].battle.push(inst(10, &["T-CHEAP"])); // cost 4
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // T-SRC4 satisfies both the Green Lv.4 (cost 4) and [Royal Base] (cost 3) lines —
                // answer the digivolve cost-line choice.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&10) {
                        saw = true;
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw,
            "the cost-4 opponent was a candidate (cap widened to 4 by 1 face-up sec)"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-4 opponent was deleted"
        );
    }

    // effect[0] [On Play]: same face-up-security-scaled delete body, driven by a direct hand play.
    #[test]
    fn on_play_deletes_within_faceup_scaled_cap() {
        let reg = Registry::new(vec![&CARD, &CHEAP, &SECMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-052".into()];
        g.players[0].security = vec![SecCard::up("T-SEC".into())]; // 1 face-up sec → cap = 4
        g.players[1].battle.push(inst(10, &["T-CHEAP"])); // cost 4
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&10) {
                        saw = true;
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw,
            "the cost-4 opponent was a candidate (cap widened to 4 by 1 face-up sec)"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-4 opponent was deleted by [On Play]"
        );
    }

    // Without any face-up security the cap is 2, so the cost-4 opponent is NOT deletable.
    #[test]
    fn digivolving_skips_when_cost_exceeds_base_cap() {
        let reg = Registry::new(vec![&CARD, &SRC4, &CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT19-052".into()];
        g.players[0].deck = vec!["T-SRC4".into()];
        g.players[1].battle.push(inst(10, &["T-CHEAP"])); // cost 4 > base cap 2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let k = e.decision().expect("d").kind.selection_kind().clone();
            assert!(
                !matches!(&k, DecisionKind::ChooseDigimon { options, .. } if options.contains(&10)),
                "the cost-4 opponent is NOT a delete candidate at base cap 2"
            );
            // Answer the digivolve cost-line choice (T-SRC4 matches both Green and [Royal Base] lines)
            // so the digivolve actually resolves and the delete effect runs at base cap 2.
            r = match k {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-4 opponent survived"
        );
    }

    // effect[2] inherited [All Turns][OPT] (When::WhenWinningBattle): the carrier deletes an opponent
    // Digimon in battle → trash the opponent's top security card.
    #[test]
    fn inherited_battle_win_trashes_opponent_security() {
        let reg = Registry::new(vec![&CARD, &SRC4, &CHEAP, &SECMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 30;
        // A carrier (top T-SRC4, DP 5000) with Vespamon buried under it — its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT19-052", "T-SRC4"]));
        let mut foe = inst(10, &["T-CHEAP"]); // DP 3000 → loses to the carrier's 5000
        foe.suspended = true; // a legal attack target
        g.players[1].battle.push(foe);
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon was deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "the opponent's top security was trashed on the battle win"
        );
    }

    // {Security}[Opponent's Turn]: while Vespamon is a FACE-UP security card, the controller's
    // [Royal Base] Digimon gain ＜Blocker＞ on the opponent's turn.
    #[test]
    fn security_zone_grants_blocker_to_royal_base() {
        let reg = Registry::new(vec![&CARD, &ROYAL_BASE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → the [Opponent's Turn] grant is live
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RB"])); // a [Royal Base] Digimon
        g.players[0].security = vec![SecCard::up("BT19-052".into())]; // Vespamon face up in security
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the [Royal Base] Digimon gained ＜Blocker＞ from the face-up Vespamon (opp turn)"
        );
    }

    // A face-DOWN Vespamon in security grants nothing (§15-14-5: only face-up zone persistents are live).
    #[test]
    fn facedown_security_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &ROYAL_BASE]);
        let mut g = Game::new();
        g.turn = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RB"]));
        g.players[0].security = vec![SecCard::down("BT19-052".into())];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "a face-down security card's {{Security}} persistent is NOT live"
        );
    }
}
