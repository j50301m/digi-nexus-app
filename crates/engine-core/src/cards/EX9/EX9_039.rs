//! EX9-039 DarkTyrannomon（ダークティラノモン） — Green Digimon, Lv.4, DP 5000, play cost 5, Champion, Dinosaur/DM/Ver.5,
//! Virus.
//! Digivolve: Green cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face
//!         down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//!         [On Play] [When Digivolving] You may place 1 card in your hand face down as this Digimon's
//!         bottom digivolution card. For each of this Digimon's face-down digivolution cards, suspend
//!         1 of your opponent's Digimon. Then, 1 of your Digimon may attack your opponent's Digimon.
//! Inherited: [On Deletion] Suspend 1 of your opponent's Digimon or Tamers.
//! Security: (none)
//!
//! References: Q4793, §11-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_039::ATTACKER_PICK;

use crate::decision::prompt::catalog::ex9_039::SUSPEND_PICK;

/// `[On Play][When Digivolving]`: optionally place 1 hand card face down, suspend N opponent Digimon
/// (N = face-down count after the place), then 1 of your Digimon may attack an opponent Digimon.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "You MAY place 1 card in your hand face down" — a yes/no then the mandatory hand pick
    // (skipped with an empty hand). Declining still runs the rest (Q4793), so this is an
    // independent processing, not a §15-7 cost.
    if !ctx.game.own_hand().is_empty()
        && let Some(place_op) = place_one_hand_facedown_step(ctx, me.clone())?
    {
        return Ok(Outcome::then_sequence(vec![place_op], move |ctx, _| {
            suspend_then_attack(ctx, me)
        }));
    }
    suspend_then_attack(ctx, me)
}

fn suspend_then_attack(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "For each of this Digimon's face-down digivolution cards, suspend 1 of your opponent's
    // Digimon." The count is read after the optional placement has resolved.
    let n = facedown_digivolution_count(ctx.game, me);
    let opp: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon());
    // Suspend MIN(N, available) DISTINCT opponent Digimon (mandatory, do-what-you-can).
    let take = n.min(opp.len());
    if take > 0 {
        let take_u8 = take.min(u8::MAX as usize) as u8;
        let batch_targets = ctx.pick_from_iids_prompt(opp, take_u8, take_u8, &SUSPEND_PICK)?;
        ops.extend(
            Simultaneous::Suspend {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    if ops.is_empty() {
        return effect_attack(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| effect_attack(ctx)))
}

fn effect_attack(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::your_digimon());
    let Some(attacker) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &ATTACKER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker,
        scope: OptionalAttackScope::Digimon,
        end_of_turn: false,
    }]))
}

/// Inherited `[On Deletion]`: suspend 1 of your opponent's Digimon or Tamers (mandatory pick).
fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_ONE_PICK)?
            .first()
        {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid: iid.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

use crate::decision::prompt::catalog::ex9_039::SUSPEND_ONE_PICK;

pub static CARD: CardDef = CardDef {
    number: "EX9-039",
    name: "ダークティラノモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DINOSAUR,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_5,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Suspend 1 of your opponent's Digimon or Tamers.",
                "【消滅時】相手のデジモン/テイマー1体をレストさせる。",
                "【消滅時】使對方1隻數碼寶貝/馴獸師休息。",
                "【消灭时】将对方的1只数码宝贝/驯兽师转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may place 1 card in your hand face down as this Digimon's bottom digivolution card. For each of this Digimon's face-down digivolution cards, suspend 1 of your opponent's Digimon. Then, 1 of your Digimon may attack your opponent's Digimon.",
                "【登場時】【進化時】自分の手札1枚をこのデジモンの進化元の下に裏向きで置ける。このデジモンの裏向きの進化元1枚ごとに、相手のデジモン1体をレストさせる。その後、自分のデジモン1体で相手のデジモンにアタックできる。",
                "【登場時】【進化時】可將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面。此數碼寶貝每有1張背面朝上的進化元卡，使對方1隻數碼寶貝休息。之後，可以使用我方1隻數碼寶貝攻擊對方的數碼寶貝。",
                "【登场时】【进化时】可以将我方1张手牌正面朝下置于此数码宝贝的进化源最下方。此数码宝贝每持有1张正面朝下的进化源，将对方的1只数码宝贝转换为休息状态。此后，可以用我方的1只数码宝贝攻击对方数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face down as this Digimon's bottom digivolution card. This effect can also activate in the breeding area.)",
                "≪トレーニング≫（メイン中、このデジモンをレストさせることで、自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置く。この効果は育成エリアでも発揮できる）",
                "《鍛鍊》（在主要階段中，使此數碼寶貝休息，即可從我方卡組上面將1張卡片背面朝上放置在此數碼寶貝的進化元下面。此效果在育成區也可以發揮）",
                "《训练》（主要阶段中，可将此数码宝贝转换为休息状态，并将我方卡组最上方的1张卡牌正面朝下置于此数码宝贝的进化源最下方。此效果在养成区中也可以发动）",
            ),
        },
    ],
    effects: &[
        Effect::staged(When::Main, TRAINING_BOX),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        // Inherited [On Deletion]: suspend 1 opponent Digimon or Tamer.
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    // ＜Training＞ can also activate in the breeding area (§3-4-7 opt-in).
    main_in_breeding: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_target_public_battle_deletion_keeps_the_resting_target_eligible() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].battle = vec![witness::instance(1, &["EX9-039", "BT25-053"])];
            let mut opponent = witness::instance(10, &["BT21-101"]);
            opponent.suspended = true;
            game.players[1 - owner].battle[0] = opponent;
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Digimon(10),
                },
            );
            assert_eq!(
                witness::default_pending_order(&mut engine, &registry, step),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, SUSPEND_ONE_PICK.text(), &[10, 11]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(engine.committed().players[owner].battle.is_empty());
            assert!(
                engine.committed().players[owner]
                    .trash
                    .iter()
                    .any(|c| c.as_str() == "EX9-039")
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
        }
    }

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place 1 hand card (opt-in), so N = 1 pre-existing + 1 placed = 2 → suspend 2 opponent
    // Digimon; then the (ready) friendly attacker may attack (declined here).
    /// A green Lv.3 for DarkTyrannomon to digivolve off.
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    // ＜Training＞ (`[Main]`): suspends itself and places the deck's top card face down.
    #[test]
    fn training_suspends_and_places_the_deck_top_facedown() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER, &SRC3]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-039"]));
        g.players[0].deck = vec!["T-OPP".into(), "T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 1 },
            &[Answer::Bool(true)], // accept the ＜Training＞ gate
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the board");
        assert!(me.suspended);
        assert_eq!(me.facedown_digivolution().len(), 1);
    }

    // [When Digivolving]: with 1 pre-existing face-down card, placing 1 more makes the count 2, so
    // 2 distinct opponent Digimon are suspended; the "then" attack is declined.
    #[test]
    fn place_then_suspend_two_then_optional_attack() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER, &SRC3]);
        let mut g = base_game();
        let mut src = inst(1, &["T-S3"]);
        src.set_facedown_digivolution(vec!["T-OPP".into()]); // 1 pre-existing face-down card
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX9-039".into(), "T-OPP".into()];
        g.players[0].deck = vec!["T-OPP".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Bool(true),         // yes, place a hand card
                Answer::Indices(vec![0]),   // which hand card
                Answer::Iids(vec![10, 11]), // suspend 2 distinct opponent Digimon
                Answer::Iids(vec![1]),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.suspended),
            "both opponent Digimon were suspended"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .facedown_digivolution()
                .len(),
            2
        );
    }

    // effect[1] `[On Play]` end-to-end: played from the hand, the same body places 1 hand card face
    // down (N becomes 1) and suspends 1 opponent Digimon. The just-played DarkTyrannomon is
    // summoning-sick and the lone opponent is unsuspended, so no "then" attack window is offered.
    #[test]
    fn on_play_places_then_suspends_one() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER, &SRC3]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-039".into(), "T-OPP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Bool(true),       // yes, place a hand card face down
                Answer::Indices(vec![0]), // the only remaining hand card
                Answer::Iids(vec![10]),   // suspend 1 opponent Digimon (N = 1)
                Answer::Iids(vec![]),     // decline the independent effect attack
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-039"))
            .expect("DarkTyrannomon landed");
        assert_eq!(
            me.facedown_digivolution(),
            vec!["T-OPP".to_string()],
            "the hand card became its bottom face-down digivolution card"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("still there")
                .suspended,
            "1 face-down card ⇒ 1 opponent Digimon suspended"
        );
        assert!(c.players[0].hand.is_empty(), "both hand cards were spent");
        assert_eq!(c.memory, 8 - 5, "the printed play cost was paid");
    }

    // Q4793: declining the place still offers the "then, 1 of your Digimon may attack" half.
    #[test]
    fn decline_place_still_offers_attack() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER, &SRC3]);
        let mut g = base_game();
        g.memory = 1; // the normal Lv.3 line crosses zero; its effect attack still resolves.
        g.players[0].battle.push(inst(1, &["T-S3"]));
        // A ready friendly attacker (entered on an earlier turn → not summoning-sick).
        g.players[0].battle.push(inst(2, &["T-OPP"]));
        g.players[0].hand = vec!["EX9-039".into(), "T-OPP".into()];
        g.players[0].deck = vec!["T-OPP".into()];
        // §11-2-7-1: only a SUSPENDED opponent Digimon is an attackable target.
        let mut opp = inst(10, &["T-OPP"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Indices(vec![]), // decline the place
                Answer::Iids(vec![2]),   // choose the attacker for the "then" attack
                Answer::Iids(vec![10]),  // and the opponent Digimon it attacks
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the granted attack traded the 4000 attacker into the 4000 defender"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OPP"),
            "the declined place left the hand card alone"
        );
        assert_eq!(
            c.memory,
            1 - 2,
            "the normal digivolve crossed zero before the independent attack"
        );
    }

    // Inherited [On Deletion]: the carrier dies in battle and the buried DarkTyrannomon suspends
    // 1 opponent Digimon OR Tamer.
    #[test]
    fn inherited_on_deletion_suspends_opp_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER, &SRC3]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-039", "T-OPP"])); // carrier 4000, EX9-039 buried
        let mut big = inst(10, &["T-OPP"]);
        big.suspended = true; // §11-2-7-1: a legal attack target
        big.buffs_mut().push(Buff::rule(
            BuffKind::Dp(4000),
            crate::DurationData::Permanent, // 8000 — the 4000 carrier loses and is deleted
        ));
        g.players[1].battle.push(big);
        g.players[1].battle.push(inst(11, &["T-OT"])); // an unsuspended opponent Tamer
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Iids(vec![11])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier lost the battle"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .expect("the Tamer is still there")
                .suspended,
            "the inherited [On Deletion] suspended the opponent Tamer"
        );
    }
}
