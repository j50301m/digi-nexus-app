//! EX9-013 BlitzGreymon ACE（ブリッツグレイモンACE） — Digimon / Red・Black / Lv.6 / DP 12000 / play 7 / Mega / Virus /
//!   [Cyborg]/[DM]/[Ver.1].
//! Digivolve (standard): Red・Black Lv.5: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[Greymon] in name or w/[DM] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the
//!     cost.)
//!   ＜Alliance＞ ＜Blocker＞
//!   [On Play] [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon.
//!   [End of Your Turn] 2 of your Digimon may DNA digivolve into [Omnimon Alter-S] in the hand. Then,
//!     1 of your Digimon may attack.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!   than those, lose 4 memory.)
//! [Inherited] ＜Security A. +1＞ (This Digimon checks 1 additional security card.)
//! [Security] (none)
//! Q&A:
//!   Q4755 — after DNA digivolving, the DNA-digivolved Digimon CAN attack using this [End of Your Turn]
//!           box (the "1 of your Digimon may attack" half can pick the just-DNA'd Digimon).
//!   Q4756 — if you DON'T use the box to DNA digivolve, you can STILL use it to have 1 Digimon attack
//!           (the two halves are independent — the attack half runs even after declining the DNA half).

use crate::card_query::catalog::ex9_013 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_013::ATTACKER_PICK;

use crate::decision::prompt::catalog::ex9_013::DNA_SET_PROMPT;

use crate::decision::prompt::catalog::ex9_013::DEDIGIVOLVE_PICK;
/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX9-013");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 3＞ 1 opponent Digimon.
fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 3 }]));
    }
    Ok(Outcome::Nothing)
}

/// A hand card named "Omnimon Alter-S" (alias-aware) that has a `DnaReq` (the DNA target).
fn is_omnimon_alter_s(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && !d.dna().is_empty()
        && query::NAME_EXACT_1.matches(&d)
}

/// `[End of Your Turn]` (Q4756: two INDEPENDENT halves): (a) 2 of your Digimon MAY DNA digivolve into
/// [Omnimon Alter-S] in the hand; (b) THEN 1 of your Digimon may attack (Q4755: the DNA result is a
/// legal attacker). The attack half runs even if the DNA half is declined.
fn end_of_your_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    // ── half (a): 2 of your Digimon may DNA digivolve into [Omnimon Alter-S] in hand ──
    let yours = ctx.all_digimons(Filter::your_digimon());
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_omnimon_alter_s))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if yours.len() >= 2 && !hand_cands.is_empty() {
        // A single named target: the first Omnimon Alter-S in hand (copies of one card number
        // are interchangeable for a by-name reference),
        // shown as the preselected sole-option target group of the one DNA window.
        if let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: hand_cands,
            },
            DnaSourceSlots::optional_pool(yours.clone()),
            None,
            &DNA_SET_PROMPT,
        )? {
            // Half (b) runs in the continuation, on the board the fusion really left.
            // `Op::DnaDigivolve` reports no iid and a failed re-validation leaves no new instance,
            // so there is nothing to forecast: the attacker pool IS the post-fusion board (which
            // already excludes the two consumed sources and includes the result, Q4755).
            return Ok(Outcome::then_sequence(
                vec![Op::DnaDigivolve {
                    hand_idx,
                    sources,
                    then: None,
                }],
                |ctx, _applied| attack_half(ctx),
            ));
        }
    }
    attack_half(ctx)
}

/// Half (b): "THEN 1 of your Digimon may attack" — a labeled gate then a named pick over the LIVE
/// board (after half (a), so the DNA result is an ordinary candidate and the consumed sources are
/// gone). Runs whether or not half (a) happened (Q4756: the halves are independent).
fn attack_half(ctx: &Ctx) -> RunResult {
    let pool = ctx.all_digimons(Filter::your_digimon());
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(pool, 0, 1, &ATTACKER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker,
        scope: OptionalAttackScope::Any,
        end_of_turn: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-013",
    name: "ブリッツグレイモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 dual-colour standard line = two single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Greymon] in name: Cost 3 (name-contains, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("グレイモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[DM] trait: Cost 3 (trait-gated, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_1,
    ],
    also_named: &["ブリッツグレイモン"],
    properties: &[
        Property::BlastDigivolve,
        Property::Overflow(4),
        Property::Alliance,
        Property::Blocker,
    ],
    effect_texts: &[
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
                "[On Play] [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン1体を≪退化3≫。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化3》。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化3》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] 2 of your Digimon may DNA digivolve into [Omnimon Alter-S] in the hand. Then, 1 of your Digimon may attack.",
                "【自分のターン終了時】自分のデジモン2体で手札の「オメガモン Alter-S」にジョグレス進化できる。その後、自分のデジモン1体でアタックできる。",
                "【我方回合結束時】可將我方2隻數碼寶貝合體進化成手牌中的「奧米加獸 Alter-S」。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合结束时】可以将我方2只数码宝贝合步进化成手牌中的“奥米加兽 Alter-S”。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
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
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_your_turn(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Two DNA materials (red Lv.6 + black Lv.6) and a DNA-capable [Omnimon Alter-S] hand card.
    static SRC_RED: CardDef = CardDef {
        number: "T-SRCR",
        name: "Srcredmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SRC_BLUE: CardDef = CardDef {
        number: "T-SRCB",
        name: "Srcbluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OMNI: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガモン Alter-S",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // A plain red Lv.5: the ＜Blast Digivolve＞ source and the normal digivolve base. Plain on
    // purpose — no [Greymon] name, no [DM] trait — so only ONE printed line fits and the engine
    // never has to ask which cost to pay.
    static L5RED: CardDef = CardDef {
        number: "T-L5R",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &OPP, &UNDER, &SRC_RED, &SRC_BLUE, &OMNI, &FILL, &L5RED, &SEC_TAMER,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].deck = vec!["T-FILL".into(); 4];
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: ＜De-Digivolve 3＞ 1 opponent Digimon — trims 3 cards off the top of its stack.
    #[test]
    fn on_play_de_digivolves_opponent() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // play cost 7
        g.players[0].hand = vec!["EX9-013".into()];
        g.players[1]
            .battle
            .push(inst(2, &["T-U", "T-U", "T-U", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![2]),
                // §16-12: declare the full peel — what the engine used to do on its own.
                Answer::Number(3),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack()),
            Some(vec!["T-U".to_string()]),
            "three cards came off the top"
        );
        assert_eq!(c.memory, 9 - 7);
    }

    // The same box on the [When Digivolving] side (the plain red Lv.5 line, cost 4).
    #[test]
    fn when_digivolving_de_digivolves_opponent() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["T-L5R"]));
        g.players[0].hand = vec!["EX9-013".into()];
        g.players[1].battle.push(inst(2, &["T-U", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack()),
            Some(vec!["T-U".to_string()]),
            "＜De-Digivolve 3＞ takes as much as there is"
        );
        assert_eq!(c.memory, 9 - 4, "the red Lv.5 line");
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: while the opponent attacks, BlitzGreymon ACE comes out of
    // the hand onto one of your Digimon for free — and the digivolution fires its [When Digivolving].
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the OPPONENT's turn — the counter window belongs to p0
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-L5R"])); // the blast source
        g.players[0].hand = vec!["EX9-013".into()];
        g.players[0].security = vec![SecCard::down("T-STM".into()); 2];
        g.players[1].battle.push(inst(20, &["T-U", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            // Two counter windows open (one per security check): take the blast in the first, let
            // the resulting [When Digivolving] de-digivolve the attacker, then decline the second.
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
                Answer::Iids(vec![20]),
                Answer::Iids(vec![]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-013"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // [End of Your Turn] half (a): 2 of your Digimon DNA digivolve into [Omnimon Alter-S] in hand.
    #[test]
    fn end_of_turn_dna_into_omnimon_alter_s() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 0; // Pass hands memory over, opening the end-of-turn window
        g.players[0].battle.push(inst(1, &["EX9-013"])); // the carrier
        g.players[0].battle.push(inst(2, &["T-SRCB"])); // blue Lv.6 (the DnaReq's left)
        g.players[0].battle.push(inst(3, &["T-SRCR"])); // red Lv.6 (its right)
        g.players[0].hand = vec!["T-OMNI".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[
                // The single DNA window: options [T-OMNI (target), EX9-013, T-SRCB, T-SRCR].
                Answer::Indices(vec![0, 2, 3]),
                Answer::Iids(vec![]), // Decline the independent attack.
            ],
        );
        let c = e.committed();
        let omni = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-OMNI"))
            .expect("the DNA result is on the field");
        assert_eq!(
            omni.stack(),
            ["T-SRCR", "T-SRCB", "T-OMNI"],
            "both sources are stacked underneath, §8-2-2-2 left source on top"
        );
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 2 && i.iid != 3),
            "the two materials are gone as separate Digimon"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OMNI".to_string()),
            "the card left the hand (what remains is the digivolve draw)"
        );
    }

    // [End of Your Turn] half (b) is INDEPENDENT (Q4756): declining the DNA half still offers the
    // attack half, and the chosen Digimon really attacks (a security card is checked).
    #[test]
    fn end_of_turn_attack_half_runs_even_when_dna_declined() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX9-013"]));
        g.players[0].battle.push(inst(2, &["T-SRCR"]));
        g.players[0].hand = vec!["T-OMNI".into()]; // present, but we decline the DNA half
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[
                Answer::Indices(vec![]), // Decline DNA.
                Answer::Iids(vec![2]),   // it is iid 2 that attacks
                Answer::Number(1),       // Attack the player; mode 0 declines.
            ],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-OMNI".to_string()], "no DNA");
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the end-of-turn attack checked a security card"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the attacker suspended on declaration"
        );
    }

    // Inherited ＜Security A. +1＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_security_attack() {
        let reg = reg();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-013", "T-OPP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }

    // The DNA digivolution did not happen (`Op::DnaDigivolve` re-validates and can no-op),
    // so the board gained nothing. Half (b) must not offer an attack by a phantom: the answer script
    // names iid 40 — the number the old forecast handed out before anything had taken it — and the
    // pick must refuse it rather than aim an attack at a Digimon that does not exist.
    #[test]
    fn a_dna_that_did_not_happen_offers_no_phantom_attacker() {
        let reg = reg();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-013"]));
        g.players[0].battle.push(inst(2, &["T-SRCB"]));
        g.players[0].battle.push(inst(3, &["T-SRCR"]));
        g.players[0].hand = vec!["T-OMNI".into()];
        let answers = [
            Answer::Indices(vec![0, 2, 3]), // the DNA window
            Answer::Iids(vec![40]),         // the number the old forecast handed out
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-013".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            end_of_your_turn(&ctx).expect("no pause")
        else {
            panic!("expected the two-step DNA-then-attack shape");
        };
        assert!(
            matches!(ops.as_slice(), [crate::OpData::DnaDigivolve { .. }]),
            "step 1 is the fusion, got {ops:?}"
        );
        // Step 2 runs on the SAME board: the fusion no-opped, so iid 40 is not there.
        let ctx2 = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-013".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &answers,
            1, // The DNA choice is already consumed.
        );
        match then(
            &ctx2,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        ) {
            Err(_) => {} // 40 is not among the candidates: the pick asks again
            Ok(crate::OutcomeData::Nothing) => {}
            Ok(other) => panic!(
                "iid 40 never entered — it must not be selectable as the attacker, got {other:?}"
            ),
        }
    }
}
