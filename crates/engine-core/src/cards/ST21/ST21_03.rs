//! ST21-03 Ikkakumon（イッカクモン） — Blue Digimon, Lv.4, DP 4000, play cost 4, Champion,
//! [Sea Beast][ADVENTURE], Vaccine, rarity C.
//! Digivolve: (a) [Special Digivolution Condition] Lv.3 w/[ADVENTURE] trait: Cost 2 (effect text)
//!            (b) Blue Lv.3: Cost 2 (the printed cost-area line. An earlier pass
//!                dropped it, believing the crawler had garbled the cost to 0; nothing was
//!                garbled — a promo printing was overwriting this card's base row).
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[ADVENTURE] trait: Cost 2
//!         [Security] At the end of the battle, play this card without paying the cost.
//!         [On Play] [When Digivolving] Trash the top 2 digivolution cards of 1 of your
//!         opponent's Digimon. Then, 1 of their Digimon with no digivolution cards can't attack
//!         or block until their turn ends.
//! Inherited: [When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand,
//!            ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none beyond the printed [Security] box above)
//! JA effect: 【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。
//!            【登場時】【進化時】相手のデジモン1体の進化元を上から2枚破棄する。その後、
//!            相手のターン終了まで、進化元を持たない相手のデジモン1体はアタックとブロックができない。
//! JA inherited: 【アタック時】[ターンに1回]自分の手札が7枚以下なら、≪1ドロー≫。
//!
//! References: §13-1-8-3, §1-3-2, §15-14-1, §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_03::RESTRICT_TARGET;
use crate::decision::prompt::catalog::st21_03::TRASH_TARGET;

// [Security] At the end of the battle, play this card without paying the cost.
fn security_play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

// [On Play] [When Digivolving] Trash the top 2 digivolution cards of 1 of your opponent's
// Digimon. Then, 1 of their Digimon with no digivolution cards can't attack or block until
// their turn ends.
fn trash_two_then_restrict(ctx: &Ctx) -> RunResult {
    // Step 1 — mandatory, ANY opponent Digimon (§1-3-2: a 0/1-under target trashes what it
    // can). No opponent Digimon at all ⇒ the whole effect skips.
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_TARGET)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDigivolution {
            iid: target,
            count: 2,
        }],
        |ctx, _applied| then_restrict_a_bare_one(ctx),
    ))
}

/// "Then, 1 of their Digimon with no digivolution cards can't attack or block until their turn
/// ends." — the pool is read on the POST-trash board (§15-8-3-7): a Digimon step 1 really stripped
/// qualifies, one whose trash was blocked still holds cards and does not.
fn then_restrict_a_bare_one(ctx: &Ctx) -> RunResult {
    let candidates: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| digivolution_card_count(ctx.game, iid) == 0)
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(restricted) = ctx
        .pick_from_iids_prompt(candidates, 1, 1, &RESTRICT_TARGET)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let duration = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: restricted.clone(),
            restriction: Restriction::Attack,
            duration: duration.clone(),
        },
        Op::Restrict {
            iid: restricted,
            restriction: Restriction::Block,
            duration,
        },
    ]))
}

// Inherited [When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, <Draw 1>.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let hand = ctx.game.hand_len(ctx.controller);
    if hand > 7 {
        // No activation ⇒ the §15-14-1 once-per-turn key is NOT spent.
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST21-03",
    name: "イッカクモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::SEA_BEAST, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【アタック時】[ターンに1回]自分の手札が7枚以下なら、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash the top 2 digivolution cards of 1 of your opponent's Digimon. Then, 1 of their Digimon with no digivolution cards can't attack or block until their turn ends.",
                "【登場時】【進化時】相手のデジモン1体の進化元を上から2枚破棄する。その後、相手のターン終了まで、進化元を持たない相手のデジモン1体はアタックとブロックができない。",
                "【登場時】【進化時】從最上面廢除對方1隻數碼寶貝的進化元卡2張。之後，在對方回合結束前，對方1隻未持有進化元的數碼寶貝無法攻擊和格擋。",
                "【登场时】【进化时】丢弃对方1只数码宝贝最上方的2张进化源。此后，直到对方的回合结束为止，对方1只没有进化源的数码宝贝无法进行攻击和阻挡。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_at_end_of_battle(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_two_then_restrict(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_two_then_restrict(ctx),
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

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FOE, &LOW, &BLOCKER, &FILL])
    }

    fn restricted_both(c: &Game, iid: crate::Iid) -> bool {
        c.players.iter().flat_map(|p| &p.battle).any(|i| {
            i.iid == iid
                && i.buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Restrict(Restriction::Attack))
                && i.buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Restrict(Restriction::Block))
        })
    }

    /// Drive the [On Play]/[When Digivolving] body's two labeled picks: step 1 → `trash_pick`,
    /// step 2 → `restrict_pick`; anything else (e.g. a security gate) answers yes.
    fn drive(
        e: &mut Engine<'_>,
        mut r: StepResult,
        trash_pick: crate::Iid,
        restrict_pick: crate::Iid,
    ) {
        while r == StepResult::AwaitDecision {
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = if label == Some(TRASH_TARGET.text().clone()) {
                e.answer_choice(Answer::Iids(vec![trash_pick]))
            } else if label == Some(RESTRICT_TARGET.text().clone()) {
                e.answer_choice(Answer::Iids(vec![restrict_pick]))
            } else {
                e.answer_choice(Answer::Bool(true))
            };
        }
    }

    // O3 (ST20-05 mirror): the revealed Ikkakumon FIGHTS its security battle first (4000
    // deletes the 3000 attacker), is THEN played for free, and its [On Play] runs: the
    // checker's surviving 1-under Digimon is the step-1 target — trashing "top 2" trashes the
    // 1 it has (§1-3-2) and leaves it naked, making it the step-2 restrict candidate.
    #[test]
    fn security_battle_then_play_then_on_play_trashes_and_restricts() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &["T-FOE"]),          // attacker (3000 — loses to Ikkakumon's 4000)
            inst(2, &["T-FOE", "T-FOE"]), // bystander with 1 digivolution card
        ];
        g.players[1].security = vec!["ST21-03".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        drive(&mut e, r, 2, 2);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker lost the §13-1-8-3 security battle — the battle ran first"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST21-03")),
            "Ikkakumon was played to its owner's field at the end of the battle"
        );
        assert!(c.players[1].security.is_empty());
        assert!(!c.players[1].trash.iter().any(|t| t == "ST21-03"));
        let bystander = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("bystander");
        assert_eq!(
            bystander.stack().len(),
            1,
            "its only digivolution card was trashed"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|t| *t == "T-FOE").count(),
            2,
            "the deleted attacker + the trashed digivolution card"
        );
        assert!(
            restricted_both(c, 2),
            "the now-naked target can't attack or block"
        );
    }

    // C-2 prediction trap: the step-1 target has exactly 2 digivolution cards — naked only
    // AFTER the (not-yet-applied) trash op. It MUST be offered in step 2; a live-state-only
    // filter would find no candidate, skip step 2, and leave it unrestricted (the asserts fail).
    #[test]
    fn on_play_two_under_target_is_offered_in_step_two() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["ST21-03".into()];
        g.players[1].battle = vec![
            inst(10, &["T-FOE", "T-FOE", "T-FOE"]), // 2 digivolution cards
            inst(11, &["T-FOE", "T-FOE"]),          // 1 — neither naked now nor the target
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(TRASH_TARGET.text().clone())
        );
        r = e.answer_choice(Answer::Iids(vec![10]));
        // Step 2 prompts (candidates = [10] via the post-op prediction) instead of skipping.
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(RESTRICT_TARGET.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target");
        assert_eq!(target.stack().len(), 1, "both digivolution cards trashed");
        assert_eq!(c.players[1].trash.len(), 2);
        assert!(restricted_both(c, 10));
        let other = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("other");
        assert_eq!(
            other.stack().len(),
            2,
            "the non-target kept its digivolution card"
        );
        assert!(other.buffs().is_empty());
    }

    // box #2 [When Digivolving] (real drive): the same body off the printed Blue Lv.3 line. The
    // source has no [ADVENTURE] trait, so only ONE digivolve line matches (no mode choice).
    #[test]
    fn when_digivolving_trashes_two_unders_and_restricts() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // Blue Lv.3 source (cost 2)
        g.players[0].hand = vec!["ST21-03".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle = vec![
            inst(10, &["T-FOE", "T-FOE", "T-FOE"]), // 2 digivolution cards
            inst(11, &["T-FOE", "T-FOE"]),          // 1 — not the target
        ];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        drive(&mut e, r, 10, 10);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("ST21-03"),
            "the digivolve landed"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "both digivolution cards were trashed"
        );
        assert!(
            restricted_both(c, 10),
            "and it can neither attack nor block"
        );
        assert_eq!(
            c.memory,
            5 - 2,
            "the printed Blue Lv.3 cost-2 line was paid"
        );
    }

    // §1-3-2 do-what-you-can: a Digimon with NO digivolution cards is a legal step-1 pick
    // (nothing trashes), stays naked, and is the step-2 candidate.
    #[test]
    fn on_play_naked_target_is_legal_and_restrictable() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["ST21-03".into()];
        g.players[1].battle = vec![inst(12, &["T-FOE"])];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        drive(&mut e, r, 12, 12);
        let c = e.committed();
        assert!(
            c.players[1].trash.is_empty(),
            "nothing to trash on a naked target"
        );
        assert!(restricted_both(c, 12));
    }

    // Box coverage: effect[2] `[When Digivolving]` — the same trash-then-restrict body on
    // the digivolve trigger (a plain Blue Lv.3 base matches only the printed line).
    #[test]
    fn when_digivolving_trashes_two_then_restricts() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-FOE"])]; // Blue Lv.3 base
        g.players[0].hand = vec!["ST21-03".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle = vec![
            inst(10, &["T-FOE", "T-FOE", "T-FOE"]), // 2 digivolution cards
            inst(11, &["T-FOE", "T-FOE"]),          // untouched bystander
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Iids(vec![10]), // step 1: trash its top 2 digivolution cards
                Answer::Iids(vec![10]), // step 2: restrict the now-naked Digimon
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "both digivolution cards were trashed"
        );
        assert!(restricted_both(c, 10));
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .map(|i| i.stack().len()),
            Some(2),
            "the non-target kept its digivolution card"
        );
        assert_eq!(c.memory, 5 - 2, "the printed Blue Lv.3 line cost 2");
    }

    // "Until their turn ends", applied on YOUR turn: the restriction survives into the
    // opponent's turn (their attack attempt is a no-op) and expires when THEIR turn ends.
    #[test]
    fn restriction_blocks_attack_until_their_turn_ends() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["ST21-03".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].security = vec!["T-LOW".into()];
        g.players[1].battle = vec![inst(12, &["T-FOE"])];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        drive(&mut e, r, 12, 12);
        // End p0's turn — the UntilNextTurn buff must survive into p1's turn.
        let mut r = e.act(Action::Pass);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.turn, 1, "the turn passed to the opponent");
        assert!(restricted_both(c, 12), "still restricted on their turn");
        // The restricted Digimon's attack declaration is an illegal no-op.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 12,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "the attack never happened");
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 12 && i.suspended),
            "no attack declaration ⇒ never suspended"
        );
        // End p1's turn: "until THEIR turn ends" ⇒ the restriction expires now.
        let mut r = e.act(Action::Pass);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.turn, 0);
        assert!(!restricted_both(c, 12), "expired at the end of their turn");
    }

    // The Block half: the restricted ＜Blocker＞ is not offered, so the attack resolves with
    // no block prompt and reaches security.
    #[test]
    fn restriction_excludes_the_blocker() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-FOE"])];
        g.players[0].hand = vec!["ST21-03".into()];
        g.players[1].battle = vec![inst(20, &["T-BLK"])]; // a naked <Blocker>
        g.players[1].security = vec!["T-LOW".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        drive(&mut e, r, 20, 20);
        assert!(restricted_both(e.committed(), 20));
        // No block prompt: the act resolves to Idle and the attack reached security.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the attack went through unblocked"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 20 && i.suspended),
            "the blocker never declared (no suspend cost paid)"
        );
    }

    fn inherited_attack_game(hand_cards: usize) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["ST21-03", "T-FOE"])]; // host top 3000
        g.players[0].hand = vec![("T-FILL".to_string()).into(); hand_cards];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-LOW".into(), "T-LOW".into()]; // host survives 1000
        g
    }

    #[test]
    fn inherited_draws_with_seven_or_fewer_in_hand() {
        let reg = registry();
        let mut e = Engine::new(inherited_attack_game(7), &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 8, "exactly 7 in hand ⇒ drew 1");
        assert_eq!(c.players[0].deck.len(), 2);
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "survived the check"
        );
    }

    #[test]
    fn inherited_no_draw_with_eight_in_hand() {
        let reg = registry();
        let mut e = Engine::new(inherited_attack_game(8), &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            8,
            "8 in hand ⇒ the gate fails, no draw"
        );
        assert_eq!(c.players[0].deck.len(), 3);
    }

    // [Once Per Turn]: a second attack the same turn does not draw again. The host stays
    // suspended after attack #1, so we clone the committed Game (the §15-14-1 key lives in
    // `Game::used_once` and survives the clone), unsuspend it, and attack again.
    #[test]
    fn inherited_draw_is_once_per_turn() {
        let reg = registry();
        let mut e = Engine::new(inherited_attack_game(0), &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 1, "attack #1 drew");
        let mut g2 = e.committed().clone();
        if let Some(host) = g2.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            host.suspended = false;
        }
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e2.committed();
        assert_eq!(c.players[1].security.len(), 0, "attack #2 did run");
        assert_eq!(c.players[0].hand.len(), 1, "no second draw the same turn");
    }
}
