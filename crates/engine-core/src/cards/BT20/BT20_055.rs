//! BT20-055 Invisimon（インビジモン） — Digimon / Black·Blue / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Cyborg]·[LIBERATOR].
//! Digivolve: Black/Blue Lv.5: Cost 3.
//! [Effect]
//!   {Security} [End of Opponent's Turn] Play this card without paying the cost.
//!   [On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon and flip your
//!     opponent's top face-down security card face up. Then, delete 1 of their Digimon with 1 or
//!     fewer digivolution cards.
//!   [Your Turn] When your Digimon check face-up security cards, you may place this Digimon's top
//!     stacked card face up as the bottom security card.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4382, Q4383, Q4384, Q4385, Q4388, Q4722.

use crate::cards::prelude::*;

fn security_eot_play(ctx: &Ctx) -> RunResult {
    let Some((player, index)) = ctx.security_slot() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaySecurityCardSelf {
        player,
        index,
    }]))
}

use crate::decision::prompt::catalog::bt20_055::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt20_055::DELETE_PICK;
use crate::decision::prompt::catalog::bt20_055::PLACE_GATE;

/// "Then, delete 1 of their Digimon with 1 or fewer digivolution cards." : the ≤1 test is
/// read on the POST-peel board (§15-8-3-7) — the ＜De-Digivolve 2＞ is exactly what pushes a target
/// down to 1 or 0 digivolution cards, and how far it goes is now the controller's declaration, so
/// no pre-op candidate list can be right.
fn delete_low_stack_opponent(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_digivolution_cards(1),
            false,
            &DELETE_PICK,
        )? {
            Some(victim) => Outcome::Sequence(vec![Op::Delete { iid: victim }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 2＞ 1 opponent + flip opp top face-down sec
/// (N5) as step 1, then the "Then" delete on the settled board.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 2,
        });
    }
    // "and flip your opponent's top face-down security card face up" — N5, always (Q4382). It also
    // keeps step 1 non-empty when there was no ＜De-Digivolve＞ target.
    ops.push(Op::FlipSecurityFaceUp { player: opp });
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        delete_low_stack_opponent(ctx)
    }))
}

/// `[Your Turn]` N6 board reactor: when your Digimon check face-up security, MAY place THIS Digimon's
/// top stacked card face up as the bottom security card.
fn when_check_face_up_security(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&PLACE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
        iid: me,
        top: false, // place at the BOTTOM of the security stack
        face_up: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-055",
    name: "インビジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    // Printed Black/Blue Lv.5 cost 3 = two single-colour OR lines (§4-24).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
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
                "[On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon and flip your opponent's top face-down security card face up. Then, delete 1 of their Digimon with 1 or fewer digivolution cards.",
                "【登場時】【進化時】相手のデジモン1体を≪退化2≫し、相手の裏向きのセキュリティを上から1枚表向きにする。その後、進化元の枚数が1枚以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化2》、從對方背面朝上的安全區最上面將1張卡片翻成正面朝上。之後，消滅對方1隻進化元卡張數在1張以下的數碼寶貝。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化2》，并将对方安防区最上方1张正面朝下的卡牌变为正面朝上。此后，消灭对方1只进化源张数不多于1张的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your Digimon check face-up security cards, you may place this Digimon's top stacked card face up as the bottom security card.",
                "【自分のターン】自分のデジモンが表向きのセキュリティをチェックしたとき、このデジモンに重ねられているカードを上から1枚セキュリティの下に表向きで置ける。",
                "【我方回合】我方數碼寶貝確認正面朝上的安全區卡片時，將疊放在此數碼寶貝最上面的1張卡片正面朝上放置在安全區下面。",
                "【我方的回合】当我方数码宝贝判定正面朝上的安防卡牌时，可以将重叠于此数码宝贝最上方的1张卡牌正面朝上置于安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Security} [End of Opponent's Turn]",
                "[セキュリティ]【相手のターン終了時】",
                "［安全區］【對方回合結束時】",
                "[安防]【对方的回合结束时】",
            )),
            text: PromptText::new(
                "{Security} [End of Opponent's Turn] Play this card without paying the cost.",
                "[セキュリティ]【相手のターン終了時】このカードをコストを支払わずに登場させる。",
                "［安全區］【對方回合結束時】這張卡片不需耗費消耗值即可登場。",
                "[安防]【对方的回合结束时】不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_eot_play(ctx),
            },
        ),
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
            When::WhenYouCheckFaceUpSecurity,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_check_face_up_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.6 opponent with a single card (≤1 dvc → a valid delete target).
    static OPP_SOLO: CardDef = CardDef {
        number: "T-SOLO",
        name: "Solomon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A face-up sec [Security] reactor not needed; a plain Option in the opponent security.
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    static BLUE5: CardDef = CardDef {
        number: "T-U5",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Neither a printed colour nor the printed level.
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // The digivolve line was once a bare cost-3 req with no colour and no level, because the `_P2`
    // face prints that cell empty and the crawler wrote that face. A req with nothing to match on
    // matches everything: a red Lv.3 could ride a Lv.6 Mega for 3. Replace the two reqs below with
    // one `DigivolveReq { cost: 3, ..EMPTY }` to fail.
    #[test]
    fn only_the_printed_black_and_blue_lv5_sources_may_digivolve() {
        let reg = Registry::new(vec![&CARD, &SRC5, &BLUE5, &RED3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // black Lv.5
        g.players[0].battle.push(inst(2, &["T-U5"])); // blue Lv.5
        g.players[0].battle.push(inst(3, &["T-R3"])); // red Lv.3
        g.players[0].hand = vec!["BT20-055".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 bonus draw source
        let legal = legal_actions(&g, &reg).expect("board query settles");
        for (target, what) in [(1, "black Lv.5"), (2, "blue Lv.5")] {
            assert!(
                legal.contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target,
                }),
                "a {what} rides the printed cost-3 line"
            );
        }
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 3,
            }),
            "a red Lv.3 must not — the printed line names a colour AND a level"
        );
    }

    #[test]
    fn dual_colour_and_liberator() {
        assert_eq!(CARD.colors, &[Color::Black, Color::Blue]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"リベレイター")
        );
        // The N6 board reactor box is registered.
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::WhenYouCheckFaceUpSecurity)
        );
    }

    // "Then, delete 1 of their Digimon with 1 or fewer digivolution cards" reads the
    // POST-peel board. The opponent's only Digimon carries 2 digivolution cards, so before the
    // ＜De-Digivolve 2＞ nothing qualifies; the peel is what makes it a legal target. Reverting the
    // clause to the pre-op board leaves the candidate set empty and the Digimon alive.
    #[test]
    fn the_peel_is_what_creates_the_delete_target() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_BASE, &OPP_TOP, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT20-055".into()];
        g.players[0].deck = vec!["T-SRC5".into()];
        // The opponent's ONLY Digimon: 2 digivolution cards → not a ≤1 target until the peel.
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP3", "T-OPPT", "T-OPPT"]));
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "peeled to 0 digivolution cards, so the Then-clause could delete it"
        );
    }

    // [On Play]: ＜De-Digivolve 2＞ trims the opponent stack, N5 flips opp top face-down sec face up,
    // then deletes 1 opponent with ≤1 dvc.
    #[test]
    fn on_play_dedigivolves_flips_and_deletes_low_dvc() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_BASE, &OPP_TOP, &OPP_SOLO, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT20-055".into()];
        g.players[0].deck = vec!["T-SRC5".into()];
        // Opponent: an over-stacked Digimon (3 cards) → ＜De-Digivolve 2＞ trims it; plus a solo Lv.6
        // (≤1 dvc) → the delete target.
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP3", "T-OPPT", "T-OPPT"]));
        g.players[1].battle.push(inst(11, &["T-SOLO"]));
        // Opponent security: a face-DOWN card to be flipped face up by N5.
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        //  the ＜De-Digivolve＞ pick offers BOTH opponents (solo iid 11 is a legal
        // target that would waste the effect — marked, not hidden), so the two ChooseDigimon
        // windows can no longer be told apart by their option lists. They are sequential: the
        // peel first, the delete second.
        let mut peeled = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if !peeled => {
                    // De-Digivolve target = the over-stacked iid 10.
                    peeled = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    // Delete (≤1 dvc) target = the solo iid 11 (iid 10 now has 1 card too, both eligible).
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // ＜De-Digivolve 2＞ trimmed iid 10 down to its Lv.3 base.
        let opp10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("iid 10 alive");
        assert_eq!(
            opp10.stack(),
            vec!["T-OPP3".to_string()],
            "＜De-Digivolve 2＞ peeled the top 2 cards"
        );
        // N5: the opponent's top security card is now face up.
        assert!(
            c.players[1].security.first().is_some_and(|s| s.faceup),
            "N5 flipped the opponent's top face-down security face up"
        );
        // The ≤1-dvc solo Digimon was deleted.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤1-dvc Digimon was deleted"
        );
    }

    // box3 [Your Turn] N6: when your Digimon check a face-up security card, may place this Digimon's
    // top stacked card face up as the bottom security card.
    #[test]
    fn checking_face_up_security_places_top_stacked_card() {
        let reg = Registry::new(vec![&CARD, &SRC5]);
        let mut g = base();
        // Invisimon on top with an under-card to place (the [Src5mon]).
        let mut atk = inst(1, &["T-SRC5", "BT20-055"]);
        atk.entered_turn = 0; // not freshly played → may attack
        g.players[0].battle.push(atk);
        g.players[0].security = vec![SecCard::down("T-SRC5".into())];
        g.players[1].security = vec![SecCard::up("T-SRC5".into())]; // ALREADY face up → checking it fires N6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // accept the N6 gate
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // §4-7-8: the top (Invisimon) moves to security; the under-card is trashed WITH it (the whole
        // instance leaves the battle area — only the top actually becomes a security card).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the whole instance left the battle area"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-SRC5"),
            "the under-card was trashed along with the top"
        );
        assert!(
            c.players[0]
                .security
                .iter()
                .any(|s| s.card == "BT20-055" && s.faceup),
            "Invisimon placed face up as the bottom security card"
        );
    }

    // G-A: the {Security}[End of Opponent's Turn] box plays Invisimon from its OWNER's
    // security to the battle area for free at the END of the opponent's turn (Q4722). Its [On Play]
    // (＜De-Digivolve＞/flip/delete) also fires — here the opponent has no Digimon, so the picks are
    // no-ops and the play resolves cleanly.
    #[test]
    fn security_eot_self_play_at_opponent_turn_end() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = base();
        g.turn = 1; // the OPPONENT (p1) is the turn player → p0's "opponent's turn"
        g.memory = -3; // on p1's side; Pass flips it and ends p1's turn
        // p0 (the security owner) has Invisimon face-up in security; p1 has no Digimon.
        g.players[0].security = vec![SecCard::up("BT20-055".into())];
        g.players[0].deck = vec!["T-SEC".into(); 5];
        g.players[1].deck = vec!["T-SEC".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "Invisimon left p0's security"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT20-055".to_string()]),
            "Invisimon played itself to its owner's battle area at the opponent's turn-end"
        );
    }
}
