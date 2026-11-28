//! EX4-050 ShadowSeraphimon（ブラックセラフィモン） — Black/Yellow Digimon, Lv.6, DP 12000, play cost 12, Mega, [Seraph],
//! Virus.
//! Digivolve: Black/Yellow Lv.5: Cost 4 (§4-24 dual-colour = two single-colour OR lines).
//! NOTE: the `tools/dtcg-card-qa.py` oracle (authoritative) gives Attribute VIRUS and digivolve
//! source BlackYellow Lv.5 (the bulk `EX4_CARDS.txt` dump's Vaccine/black-green is a stale scrape).
//! Special Digivolution Condition: [Digivolve] 1 from [Seraphimon].
//! Effect: [Opponent's Turn] When a card is removed from your security stack, ＜De-Digivolve 1＞ 1 of
//!         your opponent's Digimon.
//!         [On Deletion] ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your
//!         security stack.) Then, 1 of your opponent's Digimon gets -4000 DP for the turn for each
//!         card in your security stack.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3493 — if the [Opponent's Turn] De-Digivolve makes the attacker lose ＜Security Attack＞ (or
//!      leaves the field) before a 2nd security check, that 2nd check is not performed.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_050::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex4_050::DP_PICK;

fn on_own_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack"
    }
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if opps.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(opps, 1, 1, &DEDIGI_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| {
            let sec = ctx.game.security_len(ctx.controller);
            let mut ops = Vec::new();
            if sec > 0
                && let Some(iid) =
                    ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)?
            {
                ops.push(Op::ModifyDp {
                    iid,
                    delta: -4000 * sec as i32,
                    duration: Duration::ThisTurn,
                });
            }
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-050",
    name: "ブラックセラフィモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [Seraphimon] (bare-bracket exact name).
        DigivolveReq {
            cost: 1,
            name_exact: Some("セラフィモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SERAPH],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When a card is removed from your security stack, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【相手のターン】自分のセキュリティが減ったとき、相手のデジモン1体を≪退化1≫。",
                "【對方回合】我方安全區卡片減少時，將對方1隻數碼寶貝《退化1》。",
                "【对方的回合】当我方的安防卡牌减少时，将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.) Then, 1 of your opponent’s Digimon gets -4000 DP for the turn for each card in your security stack.",
                "【消滅時】≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）。その後、このターンの間、自分のセキュリティ1枚ごとに、相手のデジモン1体をDP-4000。",
                "【消滅時】《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。之後，此回合內，我方安全區每有1張卡片，對方1隻數碼寶貝的DP值-4000。",
                "【消灭时】《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。此后，本回合中，我方每持有1张安防卡牌，对方1只数码宝贝的DP-4000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_own_security_removed(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        // DP kept above the -8000 debuff so the exact 2×-4000 magnitude is observable (§2-5 floors
        // effective DP at 0, so a 7000-DP base would clamp and hide whether -8000 vs -7000 landed).
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: Recovery +1 (Deck), then an opponent Digimon gets -4000 per security card.
    // The attacker whose security check removes a card from YOUR stack, and an opponent Digimon
    // with a digivolution card for the ＜De-Digivolve 1＞ to bite on.
    static SEC_ATK: CardDef = CardDef {
        number: "T-SATK",
        name: "Secattackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [Opponent's Turn] (effect index 0): a card leaving YOUR security stack ＜De-Digivolve 1＞s one
    // of the opponent's Digimon.
    #[test]
    fn own_security_removal_dedigivolves_an_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP5, &FILL, &SEC_ATK]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the [Opponent's Turn] gate
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["EX4-050"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(9, &["T-SATK"])); // the attacker
        g.players[1].battle.push(inst(10, &["T-FILL", "T-O5"])); // 1 digivolution card
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack()),
            Some(vec!["T-FILL".to_string()]),
            "＜De-Digivolve 1＞ stripped the top card off the opponent's stack"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the security check really removed a card from your stack"
        );
    }

    #[test]
    fn on_deletion_recovers_and_debuffs_per_security() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for locked in [false, true] {
            let reg = Registry::new(vec![&CARD, &OPP5, &FILL, &DEL]);
            let mut g = Game::new();
            g.no_effect_security_adds_for = if locked { Some(0) } else { None };
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 5;
            g.next_iid = 40;
            // ShadowSeraphimon on the field (self, p0), a deleter, an opponent Digimon.
            g.players[0].battle.push(inst(1, &["EX4-050"]));
            g.players[0].battle.push(inst(2, &["T-DEL"]));
            g.players[0].security = vec![SecCard::down(("T-FILL".to_string()).into())]; // 1 in security
            g.players[0].deck = vec!["T-FILL".into()]; // recovery adds 1 → 2 after
            g.players[1].battle.push(inst(10, &["T-O5"])); // opponent Digimon (OPP5)
            let base = crate::effective_dp(&g, &reg, 10);
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 2 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { .. } => {
                        assert_eq!(
                            e.game().players[0].security.len(),
                            if locked { 1 } else { 2 }
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                c.players[0].security.len(),
                if locked { 1 } else { 2 },
                "Recovery reports the actual security change"
            );
            // The actual security count is 1 under the lock, otherwise 2.
            assert_eq!(
                crate::effective_dp(c, &reg, 10),
                base - if locked { 4000 } else { 8000 }
            );
        }
    }
}
