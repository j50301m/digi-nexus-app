//! EX11-043 Invisimon（インビジモン） — Digimon / Black·Blue / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Cyborg]·[LIBERATOR].
//! Digivolve: Black·Blue Lv.5: Cost 4 (§4-24 dual-colour "/" → two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Cyborg]/[Machine] trait: Cost 3 (two trait
//!   OR lines — "[Cyborg]/[Machine]" = has [Cyborg] OR has [Machine]).
//! [Effect]
//!   {Security} [End of Opponent's Turn] Play this card without paying the cost.
//!   [On Play] [When Digivolving] Flip your opponent's top face-down security card face up and return 1
//!     of their lowest play cost Digimon to the bottom of the deck. Then, this Digimon gains
//!     ＜Security A. +1＞ until your turn ends.
//!   [Your Turn] When any of your Digimon check face-up security cards, you may place this Digimon's top
//!     stacked card face up as the bottom security card.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q5879, Q5880, Q5881, Q5882, Q5885, Q5886.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_043::PLACE_GATE;
use crate::decision::prompt::catalog::ex11_043::RETURN_PICK;

/// `{Security} [End of Opponent's Turn]` (G-A): play THIS security card to its owner's field for free.
fn security_eot_play(ctx: &Ctx) -> RunResult {
    let Some((player, index)) = ctx.security_slot() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaySecurityCardSelf {
        player,
        index,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: flip opp top face-down sec face up + return 1 of their LOWEST play
/// cost Digimon to the deck bottom, then this Digimon gains ＜Security Attack +1＞ until your turn ends.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let me = ctx.self_iid.clone();
    Ok(Outcome::then_sequence(
        vec![Op::FlipSecurityFaceUp { player: opp }],
        move |ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // "return 1 of their lowest play cost Digimon to the bottom of the deck" — read effective play cost,
            // tie-broken by a labeled pick (forced when the min is unique).
            let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
            // Ruling 56: `filter_map` — a Digimon with no play cost is outside the play-cost order (Q843),
            // so it is never "the lowest play cost" and never drags the minimum to 0.
            let min_cost = CardNumber::lowest(
                opp_digimon
                    .iter()
                    .map(|i| ctx.game.effective_play_cost(ctx.registry, i)),
            );
            if min_cost.exists() {
                let tied: Vec<Iid> = opp_digimon
                    .into_iter()
                    .filter(|i| ctx.game.effective_play_cost(ctx.registry, i) == min_cost)
                    .collect();
                let target = match tied.as_slice() {
                    [only] => Some(only.clone()),
                    _ => ctx
                        .pick_from_iids_prompt(tied, 1, 1, &RETURN_PICK)?
                        .into_iter()
                        .next(),
                };
                if let Some(iid) = target {
                    ops.push(Op::ReturnToDeckBottom { iid, top: false });
                }
            }
            // "Then, this Digimon gains ＜Security A. +1＞ until your turn ends." On your own turn that's this
            // turn's end; on the opponent's turn (the {Security} EoOppT play) it survives through YOUR next turn
            // (BT23-035 idiom — resolved at apply time).
            if let Some(me) = me {
                let dur = if ctx.game.turn() == ctx.controller {
                    Duration::ThisTurn
                } else {
                    Duration::UntilEndOfYourNextTurn
                };
                ops.push(Op::GrantKeyword {
                    targets: vec![me],
                    keyword: Kw::SecurityAttack(1),
                    duration: dur,
                });
            }
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// `[Your Turn]` board reactor: when your Digimon check face-up security, MAY place THIS Digimon's top
/// stacked card face up as the bottom security card.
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
    number: "EX11-043",
    name: "インビジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    // Printed "Black·Blue Lv.5: Cost 4" → §4-24 two single-colour OR lines; + SDC "Lv.5 w/[Cyborg]/
    // [Machine]: Cost 3" → two single-trait OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["サイボーグ型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["マシーン型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::LIBERATOR],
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
                "[On Play] [When Digivolving] Flip your opponent's top face-down security card face up and return 1 of their lowest play cost Digimon to the bottom of the deck. Then, this Digimon gains ＜Security A. +1＞ until your turn ends.",
                "【登場時】【進化時】相手の裏向きのセキュリティを上から1枚表向きにし、最も登場コストの低い相手のデジモン1体をデッキの下に戻す。その後、自分のターン終了まで、このデジモンは≪Sアタック+1≫を得る。",
                "【登場時】【進化時】從對方背面朝上的安全區最上面將1張卡片翻成正面朝上、將對方1隻登場消耗值最低的數碼寶貝放回卡組下面。之後，在我方回合結束前，此數碼寶貝獲得《S攻擊+1》。",
                "【登场时】【进化时】将对方安防区最上方1张正面朝下的卡牌变为正面朝上，并将对方1只登场费用最低的数码宝贝放回到其卡组最下方。此后，直到我方的回合结束为止，此数码宝贝获得《安防攻击+1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon check face-up security cards, you may place this Digimon's top stacked card face up as the bottom security card.",
                "【自分のターン】自分のデジモンが表向きのセキュリティをチェックしたとき、このデジモンに重ねられているカードを上から1枚セキュリティの下に表向きで置ける。",
                "【我方回合】我方數碼寶貝確認正面朝上的安全區卡片時，可將疊放在此數碼寶貝最上面的1張卡片正面朝上放置在安全區下面。",
                "【我方的回合】当我方数码宝贝判定正面朝上的安防卡牌时，可以将重叠在此数码宝贝最上方的1张卡牌正面朝上置于安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Security} [End of Opponent’s Turn]",
                "{セキュリティ}【相手のターン終了時】",
                "｛安全區｝【對方回合結束時】",
                "{安防}【对方的回合结束时】",
            )),
            text: PromptText::new(
                "{Security} [End of Opponent’s Turn] Play this card without paying the cost.",
                "{セキュリティ}【相手のターン終了時】このカードをコストを支払わずに登場させる。",
                "｛安全區｝【對方回合結束時】這張卡片不需耗費消耗值即可登場。",
                "{安防}【对方的回合结束时】不支付费用登场此卡牌。",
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
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A cheap opponent Digimon (the lowest-play-cost return target).
    static OPP_CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_PRICEY: CardDef = CardDef {
        number: "T-PRICEY",
        name: "Priceymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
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

    #[test]
    fn dual_colour_and_trait_digivolve_lines() {
        assert_eq!(CARD.colors, &[Color::Black, Color::Blue]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"リベレイター")
        );
        // §4-24 two single-colour Lv.5 cost-4 lines + two single-trait Lv.5 cost-3 lines.
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.colors == [Color::Black] && d.level == Some(5) && d.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.colors == [Color::Blue] && d.level == Some(5) && d.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.traits == ["サイボーグ型"] && d.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.traits == ["マシーン型"] && d.cost == 3)
        );
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::WhenYouCheckFaceUpSecurity)
        );
    }

    // [Your Turn] (effect index 3): another of your Digimon checks a FACE-UP security card, so
    // Invisimon may put its own top card face up at the bottom of YOUR security stack.
    #[test]
    fn face_up_security_check_places_self_on_own_security_bottom() {
        let reg = Registry::new(vec![&CARD, &SRC5, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX11-043"])); // the box holder
        g.players[0].battle.push(inst(2, &["T-SRC5"])); // the attacker
        g.players[1].security = vec![
            SecCard::down("T-SEC".into()), // bottom
            SecCard::up("T-SEC".into()),   // top — the FACE-UP card that gets checked
        ];
        g.players[1].deck = vec!["T-SEC".into(); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)], // "you may place this Digimon's top stacked card…"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Invisimon left the battle area"
        );
        let placed = c.players[0]
            .security
            .first()
            .expect("it became a security card");
        assert_eq!(placed.card, "EX11-043", "…at the BOTTOM of your own stack");
        assert!(placed.faceup, "placed FACE UP");
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the face-up card really was checked"
        );
    }

    // [On Play]: flip opp top face-down sec face up, return the lowest-play-cost opponent Digimon to the
    // deck bottom, then this Digimon gains ＜Security Attack +1＞.
    #[test]
    fn on_play_flips_returns_lowest_and_grants_secatk() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_CHEAP, &OPP_PRICEY, &SEC]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["EX11-043".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 digivolve draw
        let opp_deck_before = g.players[1].deck.len();
        // Two opponent Digimon: cheap (cost 3, the return target) + pricey (cost 11).
        g.players[1].battle.push(inst(10, &["T-CHEAP"]));
        g.players[1].battle.push(inst(11, &["T-PRICEY"]));
        // Opponent security: a face-DOWN card to be flipped face up.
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
            // T-SRC5 matches TWO digivolve lines of Invisimon (Black colour cost 4 AND [Cyborg] trait
            // cost 3), so `Action::Digivolve` first asks which line (§8-1-2-1) — a `ChooseMode` over the
            // distinct costs. Take the first (cheapest). The return target itself is forced (cost-3 is
            // the unique min opponent), so no pick pauses for it.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The cheap (cost-3) Digimon returned to the opponent's deck bottom; the pricey one survives.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-play-cost Digimon returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the pricey Digimon survives"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 1,
            "returned to the deck (bottom)"
        );
        // The opponent's top security card is now face up.
        assert!(
            c.players[1].security.first().is_some_and(|s| s.faceup),
            "flipped the opponent's top face-down security face up"
        );
        // Invisimon gained ＜Security Attack +1＞.
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "gained ＜Security Attack +1＞"
        );
    }

    // G-A: the {Security}[End of Opponent's Turn] box plays Invisimon from its OWNER's security to the
    // battle area for free at the end of the opponent's turn (Q5886 loss handled by the engine). With no
    // opponent Digimon the [On Play] picks are no-ops and the play resolves cleanly.
    #[test]
    fn security_eot_self_play_at_opponent_turn_end() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = base();
        g.turn = 1; // p1 is the turn player → p0's "opponent's turn"
        g.memory = -3;
        g.players[0].security = vec![SecCard::up("EX11-043".into())];
        g.players[0].deck = vec!["T-SEC".into(); 5];
        g.players[1].deck = vec!["T-SEC".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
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
                .any(|i| i.stack() == vec!["EX11-043".to_string()]),
            "Invisimon played itself to its owner's battle area at the opponent's turn-end"
        );
    }
}
