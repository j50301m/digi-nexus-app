//! ST17-13 Magnamon（マグナモン） — Black/Blue Digimon, Lv.4, DP 7000, play cost 7, Armor Form, [Holy Warrior]
//! [Royal Knight], Free.
//! Digivolve: Black Lv.3: Cost 4 / Blue Lv.3: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve][Veemon]: Cost 3
//!         [Security] ＜De-Digivolve 1＞ 1 Digimon. At the end of the battle, 1 of your Digimon may
//!           digivolve into this card without paying the digivolution cost.
//!         ＜Blocker＞ ＜Armor Purge＞
//!         [When Digivolving] Trash the top digivolution card of 1 of your opponent's Digimon for
//!           each of that Digimon's colors. Then, return 1 of your opponent's Digimon with no
//!           digivolution cards to the hand.
//! Inherited: (none)
//!
//! - properties: ＜Blocker＞ ＜Armor Purge＞ (§16-19, A2).
//!
//! References: §13-1-8-3, §15-8-3-7, §2-3-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st17_13::BOUNCE_PROMPT;
use crate::decision::prompt::catalog::st17_13::SECURITY_DEDIGIVOLVE_PROMPT;
use crate::decision::prompt::catalog::st17_13::TRASH_PROMPT;

/// `iid`'s number of top-card colours — the A6 trash count. `0` if the instance / card can't be
/// read.
fn color_count(ctx: &Ctx, iid: Iid) -> usize {
    // Current colours (an AddColor/Override changes the trash count), via the single fold.
    ctx.game.effective_colors(ctx.registry, &iid).len()
}

fn security(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "＜De-Digivolve 1＞ 1 Digimon" — any Digimon (either side).
    if let Some(t) =
        ctx.pick_digimon_prompt(Filter::any_digimon(), false, &SECURITY_DEDIGIVOLVE_PROMPT)?
    {
        ops.push(Op::DeDigivolve { iid: t, max: 1 });
    }
    // "At the end of the battle, 1 of your Digimon may digivolve into this card …" (A9 marker;
    // `security_check` offers the free digivolve-into-this-card after the §13-1-8-3 battle).
    ops.push(Op::DigivolveThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // 1) "Trash the top digivolution card of 1 of your opponent's Digimon for each of its colours."
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PROMPT)? else {
        // No opponent Digimon at all ⇒ nothing to bounce either.
        return Ok(Outcome::Nothing);
    };
    let colors = color_count(ctx, t.clone());
    // 2) "Then, return 1 of your opponent's Digimon with no digivolution cards to the hand." — read
    //    after the trash applied (a target it left bare qualifies; a blocked trash leaves it out).
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDigivolution {
            iid: t,
            count: colors as u8,
        }],
        |ctx, _applied| bounce_one_bare(ctx),
    ))
}

/// Step 2 of `when_digivolving`: return 1 opponent Digimon with no digivolution cards — on the
/// board as it stands — to the hand.
fn bounce_one_bare(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &BOUNCE_PROMPT)?
            .first()
        {
            Some(b) => Outcome::Sequence(vec![Op::ReturnToHand { iid: b.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST17-13",
    name: "マグナモン",
    card_type: CardType::Digimon,
    form: Form::Armor,
    colors: &[Color::Black, Color::Blue],
    attribute: Attribute::Free,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: None,
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("ブイモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Blocker, Property::ArmorPurge],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash the top digivolution card of 1 of your opponent's Digimon for each of that Digimon's colors. Then, return 1 of your opponent's Digimon with no digivolution cards to the hand.",
                "【進化時】相手のデジモン1体の進化元をそのデジモンの色1色ごとに、上から1枚破棄する。その後、進化元を持たない相手のデジモン1体を手札に戻す。",
                "【進化時】對方1隻數碼寶貝每有1種顏色，從上面廢除該數碼寶貝的進化元卡1張。之後，將對方1隻未持有進化元的數碼寶貝放回手牌。",
                "【进化时】对方的1只数码宝贝每有1种颜色，丢弃该数码宝贝最上方的1张进化源。此后，将对方1只没有进化源的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] ＜De-Digivolve 1＞ 1 Digimon. At the end of the battle, 1 of your Digimon may digivolve into this card without paying the digivolution cost. ＜Blocker＞ ＜Armor Purge＞",
                "【セキュリティ】デジモン1体を≪退化1≫。バトル終了時、自分のデジモン1体をこのカードに進化コストを支払わずに進化できる。≪ブロッカー≫≪アーマー解除≫",
                "【安全區】將1隻數碼寶貝《退化1》。對戰結束時，我方1隻數碼寶貝不需耗費進化消耗值即可進化成這張卡片。",
                "【安防】将1只数码宝贝《退化1》。当战斗结束时，可以不支付进化费用将我方的1只数码宝贝进化成此卡牌。\n《阻挡者》《装甲解除》",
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
                run: |ctx| security(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 2-colour opponent Lv.4 over a Lv.3 (2 digivolution cards: trash 2 → 0 → returnable).
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP2EGG: CardDef = CardDef {
        number: "T-OE",
        name: "Oppegg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_digivolving_strips_two_then_bounces_the_bared_target() {
        // Digivolve a blue Lv.3 into Magnamon (cost 4). [When Digivolving]: the opponent's 2-colour
        // Lv.4 (over a Lv.3 + egg = 2 digivolution cards) loses 2 top digivolution cards → 0 → then
        // it is returned to the hand.
        let reg = Registry::new(vec![&CARD, &BLUE3, &OPP4, &OPP3, &OPP2EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["T-B3"])); // blue Lv.3 source
        g.players[0].hand = vec!["ST17-13".into()];
        g.players[0].deck = vec!["T-B3".into()]; // §8-1-3 draw
        g.players[1]
            .battle
            .push(stack_of(2, &["T-OE", "T-O3", "T-O4"])); // egg + Lv.3 + Lv.4 top
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The Lv.4 was stripped to 0 digivolution cards then returned to hand → off the field.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "stripped target bounced to hand"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-O4".to_string()),
            "Lv.4 returned to hand"
        );
    }

    // Regression: "for each of that Digimon's colors" counts the target's CURRENT colours.
    // A printed-red (1-colour) Lv.3 over 2 digivolution cards that an effect made red/blue (§2-2
    // gained colour, Q1728) loses 2 cards → bare → bounced. (The printed read counted 1, left one
    // card, and bounced nothing.)
    #[test]
    fn when_digivolving_counts_a_colour_gained_by_effect() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &OPP3, &OPP2EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["T-B3"]));
        g.players[0].hand = vec!["ST17-13".into()];
        g.players[0].deck = vec!["T-B3".into()];
        let mut target = stack_of(2, &["T-OE", "T-O3", "T-O3"]); // top printed RED only
        target.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the target is 2 colours NOW ⇒ 2 cards trashed ⇒ bare ⇒ bounced"
        );
    }

    // §B-3a: the 2-colour target has exactly 2 digivolution cards, but its stacked cards
    // can't be trashed by the opponent's effects (BT21-060 / Q4563) — the trash is BLOCKED. The
    // continuation reads the real board: the target still has its cards and is NOT a bounce
    // candidate; only the genuinely bare Digimon is offered.
    #[test]
    fn blocked_trash_does_not_bounce_a_digimon_that_still_has_cards() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &OPP4, &OPP3, &OPP2EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["T-B3"]));
        g.players[0].hand = vec!["ST17-13".into()];
        g.players[0].deck = vec!["T-B3".into()];
        let mut shielded = stack_of(2, &["T-OE", "T-O3", "T-O4"]); // 2 dv cards, 2 colours
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(stack_of(3, &["T-O3"])); // genuinely bare
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut bounce_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // trash target: the shielded 2-colour Lv.4
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    bounce_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let shielded = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("still on the field");
        assert_eq!(
            shielded.stack().len(),
            3,
            "the trash was blocked — nothing stripped"
        );
        if let Some(opts) = bounce_options {
            assert_eq!(opts, vec![3], "only the genuinely bare Digimon is offered");
        }
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the bare one was bounced"
        );
        assert!(
            !c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-O4".to_string()),
            "the shielded Lv.4 was NOT bounced (it still has digivolution cards)"
        );
    }

    #[test]
    fn security_dedigivolves_then_digivolves_into_magnamon_at_end_of_battle() {
        // p0 attacks the player; p1's revealed [Security] Magnamon ＜De-Digivolve 1＞s the attacker,
        // fights the security battle, then a p1 field Veemon digivolves into Magnamon for free.
        let reg = Registry::new(vec![&CARD, &VEEMON, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["T-ATK"])); // attacker (3000 DP)
        g.players[1].security = vec!["ST17-13".into()]; // Magnamon on top of p1 security
        g.players[1].battle.push(stack_of(2, &["T-VEE"])); // a [Veemon] to digivolve into Magnamon
        g.players[1].deck = vec!["T-VEE".into()]; // §8-1-3 draw on the digivolve
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Two ChooseDigimon in turn: the ＜De-Digivolve 1＞ target (any Digimon — first
                // option, the attacker, a no-op de-dig of a 1-card stack) then the end-of-battle
                // digivolve source (only the Veemon qualifies → its first option). Answer each with
                // ITS OWN first legal option so the source pick gets the Veemon, not a stale iid.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(e.events().iter().any(|event| matches!(
            event,
            ClientEvent::SecurityCardMoved {
                attack_id: Some(1),
                player: 1,
                card,
                to: Zone::BattleArea,
                to_iid: Some(2),
            } if card == "ST17-13"
        )));
        // After the battle, the Veemon digivolved into Magnamon (top is Magnamon, Veemon beneath).
        let c = e.committed();
        let vee = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source survives");
        assert_eq!(vee.stack_top().map(String::as_str), Some("ST17-13"));
        assert!(vee.stack().contains(&"T-VEE".to_string()));
        // Magnamon is no longer in the security stack (consumed by the digivolve, not trashed).
        assert!(!c.players[1].security.iter().any(|s| s == "ST17-13"));
        assert!(
            !c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"ST17-13".to_string())
        );
    }
    /// The `[Special Digivolution Condition]` bracket is BARE, so it is a §2-3-1-2 EXACT
    /// name (`name_exact`), never the §2-3-1-3 "in its name" contains field. [ExVeemon] and [DemiVeemon] ship in quantity and merely CONTAIN the bracketed name.
    ///
    /// Both fixtures are off-colour and off-level for the printed line, so the special line is the
    /// only one that can accept them — which is what makes the second assertion mean "the name
    /// criterion rejected it" and not "some other line happened not to match".
    #[test]
    fn special_line_reads_an_exact_name_not_a_contains() {
        static EXACT_SRC: CardDef = CardDef {
            number: "T-EX",
            name: "ブイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static CONTAINS_SRC: CardDef = CardDef {
            number: "T-CT",
            name: "エクスブイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EXACT_SRC, &CONTAINS_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-EX"]));
        g.players[0].battle.push(stack_of(2, &["T-CT"]));
        g.players[0].hand = vec!["ST17-13".into()];
        g.players[0].deck = vec!["T-EX".into(), "T-EX".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an exact [Veemon] satisfies the bare bracket"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "[ExVeemon] only CONTAINS the bracketed name, so no line accepts it"
        );
    }
}
