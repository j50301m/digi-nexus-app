//! EX10-058 Lilithmon（リリスモン） — Digimon / Purple / Lv.6 / DP 11000 / play cost 11 / Mega / Virus /
//!   [Demon Lord]/[Bagra Army].
//! Digivolve: Purple Lv.5: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Until your opponent's turn ends, give 1 of their Digimon or Tamers
//!     "[End of Your Turn] Delete 1 of your Digimon."
//!   [All Turns] [Once Per Turn] When any of your opponent's Digimon are played or deleted, by trashing
//!     any 2 of this Digimon's digivolution cards, you may play 1 level 4 or lower purple Digimon card
//!     from your trash without paying the cost.
//! [Special Play Condition] DigiXros -2: 2 Digimon cards w/[Bagra Army] trait.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q5157 — the "by trashing any 2" cost is all-or-nothing; trashing just 1 dv card can't meet it.
//!   Q5158 — the grant CAN be given to a Digimon not affected by effects, but if it is still unaffected
//!           at the [End of Your Turn] trigger timing, the granted effect won't trigger.
//!   Q5159 — the granted "[End of Your Turn] Delete 1 of your Digimon" belongs to the recipient's OWNER
//!           (the opponent); "your Digimon" is THAT owner's Digimon, chosen by them, even an
//!           effect-immune one (it is their own effect deleting their own Digimon).
//!   Q5160 — (inherited-effect timing edge on a trashed [Damemon]; not directly this card's box).
//!
//! - digivolve: printed "Purple Lv.5 Cost 3" (single-colour).
//!
//! - DigiXros -2: 2 [Bagra Army]-trait Digimon cards (two max-1 trait slots, cost_reduction 2).
//!
//! References: Q5168, §15-7.

use crate::cards::prelude::*;

/// Effect indices — the two trash-play boxes are one `shared_use_groups` key.
/// The granted `[End of Your Turn] Delete 1 of your Digimon` body (installed on the target).
const IDX_GRANTED_BODY: usize = 4;

use crate::decision::prompt::catalog::ex10_058::GRANT_DELETE_PICK;
use crate::decision::prompt::catalog::ex10_058::GRANT_TARGET_PICK;
use crate::decision::prompt::catalog::ex10_058::PLAY_LE4_GATE;
use crate::decision::prompt::catalog::ex10_058::PLAY_LE4_PICK;

/// A Lv.4-or-lower PURPLE Digimon card (the trash-play target).
fn purple_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && d.printed_colors().contains(&Color::Purple)
}

/// The opponent's battle-area "Digimon or Tamer" instances — the OR target set the AND-only `Filter`
/// can't express (the ST17-08 / EX6-024 idiom).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[On Play]`/`[When Digivolving]`: grant 1 opponent Digimon OR Tamer the granted `[End of Your Turn]
/// Delete 1 of your Digimon` body until the opponent's turn ends. Mandatory single pick (no "may").
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    let targets = opponent_digimon_or_tamer(ctx);
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &GRANT_TARGET_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![target],
        source: "EX10-058".to_string(),
        effect_idx: IDX_GRANTED_BODY,
        expires: until_their_turn_end(ctx),
    }]))
}

/// The ≤Lv.4 purple cards in your trash, with their trash indices.
fn play_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(purple_le4))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// The shared `[All Turns][OPT]` body: on an opponent Digimon PLAYED or DELETED, by trashing 2 of this
/// Digimon's own dv cards, MAY free-play 1 ≤Lv.4 purple from trash. The two timings share one
/// [Once Per Turn] (`shared_use_groups`, enforced by the engine's `at_cap`).
static ON_OPPONENT_PLAYED_OR_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let played = ctx
            .event
            .digimon_plays()
            .any(|play| play.player != ctx.controller);
        let deleted = ctx.event.deletions().iter().any(|member| {
            member.owner != ctx.controller
                && member.facts.as_ref().is_some_and(|facts| facts.is_digimon)
        });
        if !played && !deleted {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_LE4_GATE),
        payment: CostPlan::One(CostPart::TrashSelfDigivolution {
            count: 2,
            prompt: &crate::ctx::CHOSEN_TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7 (Q3663): the trash is read, and chosen from, on the post-cost
            // board — the two digivolution cards the cost just trashed are candidates there.
            let cands = play_candidates(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((idx, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_LE4_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Trash,
                index: idx,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

/// GRANTED body (`ActiveAt::Granted`, `When::EndOfTurn`): at the end of the recipient OWNER's turn,
/// delete 1 of that owner's Digimon (Q5159 — `ctx.controller` = the recipient owner).
fn granted_delete_your_digimon(ctx: &Ctx) -> RunResult {
    // "[End of Your Turn]" = the end of the recipient owner's turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if let Some(victim) =
        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_DELETE_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX10-058",
    name: "リリスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DEMON_LORD, crate::TypeTrait::BAGRA_ARMY],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                card_type: Some(CardType::Digimon),
                traits: &["バグラ軍"],
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                card_type: Some(CardType::Digimon),
                traits: &["バグラ軍"],
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until your opponent's turn ends, give 1 of their Digimon or Tamers \"[End of Your Turn] Delete 1 of your Digimon.\"",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン/テイマー1体に「【自分のターン終了時】自分のデジモン1体を消滅させる。」の効果を与える。",
                "【登場時】【進化時】在對方回合結束前，造成對方1隻數碼寶貝/馴獸師「【我方回合結束時】消滅我方1隻的數碼寶貝。」的效果。",
                "【登场时】【进化时】直到对方的回合结束为止，给与对方的1只数码宝贝/驯兽师“【我方的回合结束时】消灭我方的1只数码宝贝。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon are played or deleted, by trashing any 2 of this Digimon's digivolution cards, you may play 1 level 4 or lower purple Digimon card from your trash without paying the cost.",
                "【お互いのターン】[ターンに1回]相手のデジモンが登場/消滅したとき、このデジモンの進化元を選んで2枚破棄することで、自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝登場/消滅時，選擇並廢除2張此數碼寶貝的進化元卡，從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当对方的数码宝贝登场/被消灭时，可选择并丢弃此数码宝贝的2张进化源，并可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[4],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] Delete 1 of your Digimon.",
                "【自分のターン終了時】自分のデジモン1体を消滅させる。",
                "【我方回合結束時】消滅我方1隻的數碼寶貝。",
                "【我方的回合结束时】消灭我方的1只数码宝贝。",
            ),
        },
    ],
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &ON_OPPONENT_PLAYED_OR_DELETED_STAGES,
        };
        &[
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
            // idx 2 / idx 3 share one [Once Per Turn] (`shared_use_groups` below).
            BOX_0.at(When::WhenPlayed),
            BOX_0.at(When::OnAnyDeletion),
            // idx 4 = the GRANTED [End of Your Turn] Delete-1-of-your body (ActiveAt::Granted keeps it out
            // of the printed sweeps; it fires only once installed onto an opponent Digimon/Tamer).
            Effect::new(
                When::EndOfTurn,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Granted,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| granted_delete_your_digimon(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    const IDX_TRASHPLAY_WHEN_PLAYED: usize = 2;
    const IDX_TRASHPLAY_ON_DELETION: usize = 3;

    use super::*;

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
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static P4: CardDef = CardDef {
        number: "T-P4",
        name: "Purplefour",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The Purple Lv.5 source the printed cost-3 line accepts.
    static P5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefive",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A wall p1 keeps alive to kill p0's own Digimon without losing one of its own.
    static WALL: CardDef = CardDef {
        number: "T-WALL",
        name: "Wallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 11000);
        assert_eq!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["魔王型", "バグラ軍"]
        );
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].cost, 3);
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert_eq!(
            CARD.digixros[0].materials.len(),
            2,
            "DigiXros -2: 2 [Bagra Army]"
        );
        assert_eq!(CARD.effects[IDX_GRANTED_BODY].active_at, ActiveAt::Granted);
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &OPP, &OPP_TAMER, &P4, &UNDER, &P5, &WALL])
    }

    /// Does `iid` (owned by `p`) carry the granted `[End of Your Turn]` body?
    fn has_grant(g: &Game, p: Pid, iid: crate::Iid) -> bool {
        g.players[p]
            .battle
            .iter()
            .find(|i| i.iid == iid)
            .is_some_and(|i| {
                i.installed()
                    .iter()
                    .any(|ins| ins.source == "EX10-058" && ins.effect_idx == IDX_GRANTED_BODY)
            })
    }

    // [On Play] grants the body to the chosen opponent Digimon OR Tamer, and at the end of THAT
    // owner's turn it deletes one of THEIR Digimon (Q5159).
    #[test]
    fn grants_end_of_turn_delete_to_opp_digimon_or_tamer() {
        let reg = reg();
        let mut g = base();
        g.memory = 10;
        g.players[0].deck = vec!["T-P4".into(); 5];
        g.players[0].hand = vec!["EX10-058".into()];
        g.players[1].deck = vec!["T-OPP".into(); 5];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OTAM"])); // a Tamer target is also legal
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Number(2), Answer::Iids(vec![11])],
        );
        assert!(
            has_grant(e.committed(), 1, 11),
            "the opponent's Tamer carries the granted box"
        );
        assert!(!has_grant(e.committed(), 1, 10));
        // Play cost 11 against a capped 10 memory hands the turn over; end that turn and the granted
        // body fires for its owner, who must delete one of their own Digimon (the Tamer is not one).
        assert_eq!(e.committed().turn, 1);
        act_scripted(&mut e, Action::Pass, &[Answer::Iids(vec![10])]);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the recipient's owner deleted their own Digimon"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    // [When Digivolving] grants the same body — and it stays silent at the end of the GRANTER's turn
    // ("[End of YOUR Turn]" belongs to the recipient's owner).
    #[test]
    fn when_digivolving_grants_and_body_skips_granters_turn() {
        let reg = reg();
        let mut g = base();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-P5"]));
        g.players[0].hand = vec!["EX10-058".into()];
        g.players[0].deck = vec!["T-P4".into(); 5];
        g.players[1].deck = vec!["T-OPP".into(); 5];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
        assert!(has_grant(e.committed(), 1, 10));
        assert_eq!(e.committed().memory, 5 - 3, "still the granter's turn");
        // Ending the GRANTER's turn must not fire the recipient's "[End of Your Turn]" box.
        act_scripted(&mut e, Action::Pass, &[]);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "nothing was deleted at the end of the granter's turn"
        );
    }

    // [All Turns][OPT] on an OPPONENT Digimon PLAYED: trash 2 own dv cards → free-play a ≤Lv.4 purple.
    #[test]
    fn opp_played_trashes_two_and_plays_le4_purple() {
        let reg = reg();
        let mut g = base();
        g.turn = 1; // the opponent plays on their own turn
        g.memory = -10;
        g.players[0]
            .battle
            .push(inst(1, &["T-U", "T-U", "EX10-058"])); // 2 dv cards to pay
        g.players[0].trash = vec!["T-P4".into()];
        g.players[1].hand = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 1, idx: 0 },
            &[Answer::Indices(vec![0, 1]), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("リリスモン");
        assert_eq!(
            me.stack(),
            vec!["EX10-058".to_string()],
            "both digivolution cards paid the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-P4".to_string()]),
            "the ≤Lv.4 purple Digimon entered play from the trash"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-U".to_string(), "T-U".to_string()],
            "the trash now holds the two spent digivolution cards"
        );
    }

    /// p0's Lilithmon (iid 1, `under` digivolution cards) kills p1's suspended Digimon, running
    /// `script` through the `[All Turns][OPT]` on-deletion box.
    fn kill_opponent_digimon(under: &[&str], script: &[Answer]) -> Game {
        let reg = reg();
        let mut g = base();
        let mut stack: Vec<&str> = under.to_vec();
        stack.push("EX10-058");
        g.players[0].battle.push(inst(1, &stack));
        g.players[0].trash = vec!["T-P4".into()];
        let mut victim = inst(20, &["T-OPP"]);
        victim.suspended = true;
        g.players[1].battle.push(victim);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            script,
        );
        e.committed().clone()
    }

    // [All Turns][OPT] on an OPPONENT Digimon DELETED: same body, other timing.
    #[test]
    fn opp_deleted_trashes_two_and_plays_le4_purple() {
        let c = kill_opponent_digimon(
            &["T-U", "T-U"],
            &[Answer::Indices(vec![0, 1]), Answer::Indices(vec![0])],
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("リリスモン");
        assert_eq!(me.stack(), vec!["EX10-058".to_string()]);
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-P4".to_string()])
        );
    }

    // Q3663: with an EMPTY trash the digivolution cards the cost trashes are themselves ≤Lv.4 purple
    // Digimon — the gate must be offered, and one of them is then the play candidate.
    #[test]
    fn dv_cards_paid_as_cost_are_themselves_the_play_candidates() {
        let reg = reg();
        let mut g = base();
        g.turn = 1; // the opponent plays on their own turn
        g.memory = -10;
        g.players[0]
            .battle
            .push(inst(1, &["T-U", "T-U", "EX10-058"])); // purple Lv.3 dv cards
        g.players[1].hand = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 1, idx: 0 },
            &[Answer::Indices(vec![0, 1]), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("リリスモン");
        assert_eq!(
            me.stack(),
            vec!["EX10-058".to_string()],
            "both digivolution cards paid the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-U".to_string()]),
            "one of the cards just trashed as the cost was played from the trash"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-U".to_string()],
            "the other spent digivolution card stays in the trash"
        );
    }

    // §15-7-5: nothing ≤Lv.4 purple in the trash, and the two digivolution cards the cost trashes
    // are not candidates either — the gate is still offered and saying yes really pays it.
    #[test]
    fn the_gate_is_offered_with_nothing_to_play() {
        let reg = reg();
        let mut g = base();
        g.turn = 1; // the opponent plays on their own turn
        g.memory = -10;
        // Red Lv.6 digivolution cards: payable, but never a ≤Lv.4 purple play candidate.
        g.players[0]
            .battle
            .push(inst(1, &["T-WALL", "T-WALL", "EX10-058"]));
        g.players[1].hand = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PLAY_LE4_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLAY_LE4_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Indices(vec![0, 1])),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("リリスモン");
        assert_eq!(
            me.stack(),
            vec!["EX10-058".to_string()],
            "the cost really was paid — both digivolution cards went"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-WALL").count(),
            2,
            "they are in the trash, but neither is a ≤Lv.4 purple Digimon to play"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // Q5157: with only 1 digivolution card the cost is unpayable → nothing is asked or spent.
    #[test]
    fn one_dv_card_cannot_pay() {
        let c = kill_opponent_digimon(&["T-U"], &[]);
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("リリスモン");
        assert_eq!(me.stack(), vec!["T-U".to_string(), "EX10-058".to_string()]);
        assert_eq!(c.players[0].trash, vec!["T-P4".to_string()]);
    }

    /// Round 5 — the other direction of `shared_opt_suppresses_second_timing`: with the
    /// OnAnyDeletion box (idx 3) already spent this turn, an opponent PLAY (idx 2) asks nothing and
    /// spends nothing. The pair is ONE [Once Per Turn] (`shared_use_groups`), enforced by the
    /// engine's `at_cap`. Revert proof: delete the `shared_use_groups` line → this drive pauses on
    /// the activation gate (and the sibling test below deletes two dv cards) → red.
    #[test]
    fn shared_opt_suppresses_first_timing_too() {
        let reg = reg();
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0]
            .battle
            .push(inst(1, &["T-U", "T-U", "EX10-058"]));
        g.players[0].trash = vec!["T-P4".into()];
        g.players[1].hand = vec!["T-OPP".into()];
        g.set_top_use_count(1, IDX_TRASHPLAY_ON_DELETION, 1);
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 1, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(c.players[0].trash, vec!["T-P4".to_string()]);
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("リリスモン");
        assert_eq!(me.stack().len(), 3, "the cost was never paid");
    }

    // The shared [Once Per Turn]: with the WhenPlayed box (idx 2) already spent this turn, the
    // OnAnyDeletion box (idx 3) is suppressed even though it has never fired itself.
    #[test]
    fn shared_opt_suppresses_second_timing() {
        let reg = reg();
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-U", "T-U", "EX10-058"]));
        g.players[0].trash = vec!["T-P4".into()];
        g.set_top_use_count(1, IDX_TRASHPLAY_WHEN_PLAYED, 1);
        let mut victim = inst(20, &["T-OPP"]);
        victim.suspended = true;
        g.players[1].battle.push(victim);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.players[0].trash, vec!["T-P4".to_string()]);
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("リリスモン");
        assert_eq!(me.stack().len(), 3, "the cost was never paid");
    }

    // Own-side deletion does NOT trigger ("your OPPONENT's Digimon are ... deleted").
    #[test]
    fn own_deletion_does_not_trigger() {
        let reg = reg();
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-U", "T-U", "EX10-058"]));
        g.players[0].battle.push(inst(2, &["T-U"])); // the sacrifice: 2000 DP
        g.players[0].trash = vec!["T-P4".into()];
        let mut wall = inst(20, &["T-WALL"]);
        wall.suspended = true;
        g.players[1].battle.push(wall);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[],
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2), "it died");
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("リリスモン");
        assert_eq!(me.stack().len(), 3, "an OWN deletion pays no cost");
    }
}
