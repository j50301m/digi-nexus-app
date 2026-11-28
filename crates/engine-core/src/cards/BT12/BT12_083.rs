//! BT12-083 Arresterdramon: Superior Mode（アレスタードラモン：スペリオルモード） — Digimon / Purple / Lv.5 / DP 10000 / play 9
//! digivolve: Purple Lv.4 cost 4; [Special Digivolution Condition] [Digivolve] 4 from red, black,
//!   or purple Lv.4 w/＜Save＞ text (3 OR lines)
//! Traits: (none) · Form Ultimate · Attribute Vaccine
//! [Effect]
//!   [When Digivolving] Place 1 of your opponent's level 3 or lower Digimon as the bottom
//!     digivolution card of another of your opponent's Digimon or under an opponent's Tamer. For
//!     each Tamer with a different color you have in play, add 1 to the maximum level you can choose
//!     with this effect.
//!   [End of Your Turn][Once Per Turn] If this Digimon has 4 or more digivolution cards, this
//!     Digimon may attack without suspending.
//! [Inherited]
//!   [When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, ＜Draw 1＞.
//! [Security] (none)
//!
//! References: Q2216, Q2217, Q2218, Q4995, Q4998.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_083::EOT_ATTACK_GATE;
use crate::decision::prompt::catalog::bt12_083::HOST_PICK;
use crate::decision::prompt::catalog::bt12_083::SOURCE_PICK;

fn when_digivolving_place(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Max level = 3 + (distinct colours across YOUR Tamers in play). `tamer_total_colors` counts
    // each colour once across all your Tamers (a multicolour Tamer contributes each of its
    // colours, Q2216).
    let extra = common::tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |_| true);
    let max_level = (3 + extra).min(u8::MAX as usize) as u8;
    // "1 of your opponent's level 3-or-lower (+extra) Digimon" — the SOURCE to be placed under a host.
    let source = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(max_level),
        false,
        &SOURCE_PICK,
    )?;
    let Some(source) = source else {
        return Ok(Outcome::Nothing);
    };
    // The HOST: ANOTHER opponent's Digimon (not the just-chosen source, not this card) OR an
    // opponent's Tamer. Q2218: `Filter::legal` does NOT check immunity — an effect-immune target
    // stays SELECTABLE here; §15-1-3/§15-15-5-3 immunity is enforced at op-resolution in
    // `place_under_as_digivolution` (an immune source/host no-ops). Build the OR-set explicitly (an
    // AND-only Filter can't express "Digimon OR Tamer").
    let mut hosts: Vec<Iid> = ctx
        .game
        .legal(
            ctx.registry,
            &Filter::opponent_digimon().exclude(Some(source.clone())),
            ctx.controller,
        )
        .into_iter()
        .filter(|iid| *iid != me)
        .collect();
    // Opponent's Tamers as hosts: the AND-only field `Filter` has no Tamer constructor, so build the
    // iid list by hand (the BT12-057 / ST17-08 idiom) — every opponent instance whose top is a
    // Tamer.
    let opp = 1 - ctx.controller;
    {
        hosts.extend(
            ctx.game
                .battle(opp)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
                .map(|i| i.iid()),
        );
    }
    if hosts.is_empty() {
        return Ok(Outcome::Nothing); // no affect-able host → the placement can't happen
    }
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    // N5: the any-side placement (opp Digimon → its bottom digivolution card; opp Tamer → bottom of
    // its under-Tamer stack). The source LEAVES the field, its under-cards trashed (Q4995, engine).
    Ok(Outcome::Sequence(vec![Op::PlaceUnderAsDigivolution {
        source,
        host,
    }]))
}

fn end_of_turn_attack(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has 4 or more digivolution cards" (= cards below the top).
    let under = ctx.game.instance(&me).map_or(0, |i| i.digivolution_len());
    if under < 4 {
        return Ok(Outcome::Nothing);
    }
    // Pre-filter a Digimon that can't possibly attack so the gate is never a dead question. (The op
    // re-validates full legality.) G4: this attack is "without suspending", so a SUSPENDED attacker
    // is STILL offered (Q4998) and `Restriction::Suspend` is irrelevant (it never suspends) — only a
    // genuine "can't attack" bar (summoning sickness without ＜Rush＞, `Restriction::Attack`) blocks it.
    let summoning_sick = ctx.game.instance(&me).is_some_and(|i| i.played_this_turn());
    if (summoning_sick && !ctx.has_keyword(&me, Property::Rush))
        || ctx.restricted(&me, Restriction::Attack)
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&EOT_ATTACK_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
        attacker: me,
        suspend: false, // G4 (Q4998): attack without suspending, usable while suspended
    }]))
}

/// Inherited `[When Attacking][Once Per Turn]`: if this Digimon has ＜Save＞ in its text, ＜Draw 1＞.
/// §4-23-2: the Digimon's text is its TOP card's own print.
fn inherited_save_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [When Attacking] is your-turn only by definition
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *iid != me {
        return Ok(Outcome::Nothing); // self-trigger: only when THIS Digimon attacks
    }
    // Through the SHARED read rather than a hand-copy: every BT12 ＜Save＞ gate calls
    // `top_prints_save`, so a change to what "prints ＜Save＞" means reaches them together.
    if !crate::card_query::catalog::bt12_083::SAVE_TEXT.matches_top(ctx.game, ctx.registry, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-083",
    name: "アレスタードラモン：スペリオルモード",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::DRAGON],
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        // Printed Purple Lv.4 line.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "4 from red/black/purple Lv.4 w/＜Save＞ text" — one OR
        // line per colour (§4-23 `prints_save`).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has ＜Save＞ in its text, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【アタック時】[ターンに1回]このデジモンに≪セーブ≫の記述があるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【攻擊時】［每回合1次］此數碼寶貝有記載《儲存》時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【攻击时】[每回合1次]当此数码宝贝记述有《保存》时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Place 1 of your opponent's level 3 or lower Digimon as the bottom digivolution card of another of your opponent's Digimon or under an opponent's Tamer. For each Tamer with a different color you have in play, add 1 to the maximum level you can choose with this effect.",
                "【進化時】Lv.3以下の相手のデジモン1体を他の相手のデジモンの進化元の下か、相手のテイマーの下に置く。異なる色を持つ自分のテイマー1体ごとに、この効果で選べるLv.+1。",
                "【進化時】將對方1隻Lv.3以下的數碼寶貝放置在對方其他的數碼寶貝進化元下面、或對方馴獸師下面。我方每有1隻不同顏色的馴獸師，使用此效果可以選擇的Lv.+1。",
                "【进化时】将对方1只等级不高于Lv.3的数码宝贝，置于对方其它数码宝贝的进化源最下方或对方驯兽师的下方。我方场上每存在1张拥有不同颜色的驯兽师，通过此效果可以选择的Lv.+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn][Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn][Once Per Turn] If this Digimon has 4 or more digivolution cards, this Digimon may attack without suspending.",
                "【自分のターン終了時】[ターンに1回]このデジモンの進化元が4枚以上あるとき、このデジモンでレストせずにアタックできる。",
                "【我方回合結束時】［每回合1次］此數碼寶貝的進化元卡有4張以上時，此數碼寶貝可以不置為休息狀態進行攻擊。",
                "【我方的回合结束时】[每回合1次]当此数码宝贝持有4张或更多进化源时，可以不将此数码宝贝转换为休息状态而进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_place(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_attack(ctx),
            },
        ),
        // Inherited box (fires when THIS card is a digivolution card under the attacking Digimon).
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_save_draw(ctx),
            },
        ),
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {

    /// A top whose OWN 【消滅時】≪セーブ≫ is printed in its main box. §4-23-3: it has ＜Save＞ in
    /// its text even while nothing can make that box act.
    static SAVE_TOP: CardDef = CardDef {
        number: "T-SAVETOP",
        name: "Savetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top whose ＜Save＞ is printed only in its OWN inherited box — the case §4-23-3 names.
    /// The engine keeps ONE `prints_save` flag per card, so at this level it is the same fact as
    /// [`SAVE_TOP`]; both are here because the rule lists them separately.
    static SAVE_TOP_INHERITED: CardDef = CardDef {
        number: "T-SAVEINH",
        name: "Saveinhmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        prints_save: true,
        ..CardDef::EMPTY
    };
    /// A top that prints no ＜Save＞ anywhere.
    static NO_SAVE_TOP: CardDef = CardDef {
        number: "T-NOSAVE",
        name: "Nosavemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    /// The opponent this attack has to have in front of it.
    static SAVE_FOE: CardDef = CardDef {
        number: "T-SAVEFOE",
        name: "Savefoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    use super::*;

    static OPP_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    static OPP_HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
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
    static MY_TAMER_RB: CardDef = CardDef {
        number: "T-MTAM",
        name: "Mytamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Blue], // 2 distinct colours → max level 3 + 2 = 5
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A ＜Save＞-printing Lv.4 source for the inherited-Save test.
    static SAVE_SRC: CardDef = CardDef {
        number: "T-SAVE",
        name: "Savemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        prints_save: true,
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: place an opp Lv.3 Digimon under an opp Tamer (bottom). The placed Digimon
    // leaves the field; its under-card is trashed (Q4995).
    #[test]
    fn when_digivolving_places_opp_under_opp_tamer() {
        // SAVE_SRC (T-SAVE) is the field source AND the deck draw filler, so it MUST be registered —
        // otherwise the digivolve has no resolvable source and is rejected as illegal.
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_UNDER, &OPP_TAMER, &SAVE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        // Player 0 (me): Arresterdramon: SM on the field as a fresh top to fire WhenDigivolving via
        // a real digivolve. Simplify: place a Lv.4 source and digivolve into this card.
        g.players[0].battle.push(on_field(1, &["T-SAVE"])); // a purple Lv.4 ＜Save＞ source
        g.players[0].hand = vec!["BT12-083".into()];
        g.players[0].deck = vec!["T-SAVE".into(); 3]; // §8-1-3 draw
        // Player 1 (opp): a Lv.3 Digimon (with an under-card) + a Tamer host.
        g.players[1].battle.push(on_field(10, &["T-UND", "T-LOW"])); // top T-LOW, under T-UND
        g.players[1].battle.push(on_field(11, &["T-OTAM"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // T-SAVE matches both Purple Lv.4 digivolve lines (the plain line + the w/＜Save＞
                // line) → the engine may ask which line; pick line 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // Two sequential single-option picks: the SOURCE (offers [10]) then the HOST (offers
                // [11], the opp Tamer — the source iid 10 is excluded from hosts). Answer each with the
                // single offered iid.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the placed opp Digimon left the field"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-UND"),
            "its under-card was trashed (Q4995)"
        );
        let tamer = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("the opp Tamer");
        assert_eq!(
            tamer.stack_bottom().map(String::as_str),
            Some("T-LOW"),
            "placed at the BOTTOM of the under-Tamer stack"
        );
    }

    // The dynamic max level: with a 2-colour Tamer in play, the cap is 3 + 2 = 5 (a Lv.5 opp Digimon
    // is choosable).
    #[test]
    fn max_level_scales_with_distinct_tamer_colours() {
        let reg = Registry::new(vec![&CARD, &OPP_HOST, &OPP_TAMER, &MY_TAMER_RB]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["BT12-083"])); // the digivolved card (already on top)
        g.players[0].battle.push(on_field(2, &["T-MTAM"])); // a 2-colour Tamer → +2 max level
        g.players[1].battle.push(on_field(10, &["T-HOST"])); // a Lv.5 opp Digimon (the source)
        g.players[1].battle.push(on_field(11, &["T-OTAM"])); // the host Tamer
        // Drive the WhenDigivolving run directly via a Ctx by re-triggering: simplest is to assert the
        // candidate pool through the run's filter — use a fresh engine main-activation is not the
        // box; instead check `tamer_total_colors` and the Filter cap match.
        let extra = common::tamer_total_colors(crate::state::Board::full(&g, 0), &reg, 0, |_| true);
        assert_eq!(extra, 2, "a red/blue Tamer contributes 2 distinct colours");
        let cap = (3 + extra) as u8;
        let choosable = crate::FilterData::opponent_digimon()
            .max_level(cap)
            .legal(&g, &reg, 0);
        assert!(
            choosable.contains(&10),
            "a Lv.5 opp Digimon is choosable at cap 5"
        );
    }

    // [End of Your Turn]: with 4+ digivolution cards, the attack box is offered and the attack runs
    // WITHOUT suspending the attacker (G4 / Q4998).
    #[test]
    fn end_of_turn_attack_offered_with_four_undercards() {
        let reg = Registry::new(vec![&CARD, &OPP_HOST, &SAVE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0; // Pass pushes memory to p1, ending p0's turn → the [End of Your Turn] window
        g.next_iid = 100;
        // 4 digivolution cards under the top (5-card stack).
        g.players[0].battle.push(on_field(
            1,
            &["T-SAVE", "T-SAVE", "T-SAVE", "T-SAVE", "BT12-083"],
        ));
        g.players[1].security = vec![SecCard {
            card: "T-SAVE".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                offered = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered = true;
                    e.answer_choice(Answer::Bool(true)) // accept the end-of-turn attack
                }
                // The EndOfTurnAttack target mode pick: mode 1 = the first legal target.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            offered,
            "the [End of Your Turn] attack was offered with 4+ digivolution cards"
        );
        let c = e.committed();
        // The attack ran a security check (player attack).
        assert!(
            c.players[1].security.is_empty(),
            "the end-of-turn attack checked p1's security"
        );
        // G4 (Q4998): "without suspending" — the attacker did NOT suspend on declaration.
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the attacker stayed UNsuspended (attacked without suspending)"
        );
    }

    // G4 (Q4998): the EOT attack is offered EVEN WHILE the attacker is already suspended, and it
    // attacks without suspending. Revert `END_OF_TURN_NO_SUSPEND` / the suspended pre-filter and the
    // attack is no longer offered → this fails.
    #[test]
    fn end_of_turn_attack_works_while_suspended() {
        let reg = Registry::new(vec![&CARD, &OPP_HOST, &SAVE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        let mut atk = on_field(1, &["T-SAVE", "T-SAVE", "T-SAVE", "T-SAVE", "BT12-083"]);
        atk.suspended = true; // ALREADY suspended
        g.players[0].battle.push(atk);
        g.players[1].security = vec![SecCard {
            card: "T-SAVE".into(),
            faceup: false,
        }];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                offered = true;
            }
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            offered,
            "the EOT attack is offered even while the attacker is suspended (Q4998)"
        );
        assert!(
            e.committed().players[1].security.is_empty(),
            "the suspended attacker still attacked the player (security checked)"
        );
    }

    // Inherited [When Attacking]: a carrier whose TOP prints ＜Save＞ draws 1 when it attacks
    // (this Digimon "has ＜Save＞ in its text", §4-23-2).
    #[test]
    fn inherited_save_draws_on_attack() {
        let reg = Registry::new(vec![&CARD, &SAVE_SRC, &OPP_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        // Carrier: a top Digimon with BT12-083 buried (so the inherited box is live) AND a
        // ＜Save＞-printing card in the stack → "has ＜Save＞ in its text".
        g.players[0]
            .battle
            .push(on_field(1, &["T-SAVE", "BT12-083", "T-SAVE"]));
        g.players[0].deck = vec!["T-SAVE".into(); 3]; // draw source
        g.players[1].security = vec![SecCard {
            card: "T-SAVE".into(),
            faceup: false,
        }];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before_hand + 1,
            "the inherited ＜Save＞-in-text box drew 1 on attack"
        );
    }
    /// §4-23-2: "this Digimon has ＜Save＞ in its text" is its TOP card's own print. The ＜Save＞
    /// on a buried digivolution card is that card's; the top's own — whether printed in its main
    /// box or in its own inherited box (§4-23-3) — is the Digimon's.
    #[test]
    fn the_carriers_top_decides_whether_it_has_save_in_its_text() {
        let fired = |top: &str| {
            let reg = Registry::new(vec![
                &CARD,
                &SAVE_TOP,
                &SAVE_TOP_INHERITED,
                &NO_SAVE_TOP,
                &SAVE_FOE,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 30;
            g.players[0].battle.push(Instance::new(
                1,
                vec![
                    "T-SAVETOP".to_string(),
                    "BT12-083".to_string(),
                    top.to_string(),
                ],
            ));
            g.players[1]
                .battle
                .push(Instance::new(10, vec!["T-SAVEFOE".to_string()]));
            g.players[0].deck = vec!["T-NOSAVE".into(); 5];
            g.players[1].deck = vec!["T-SAVEFOE".into(); 5];
            g.players[1].security = vec!["T-SAVEFOE".into(); 3];
            let before = g.players[0].hand.len();
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                let answer = match kind {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        Answer::Iids(options.first().copied().into_iter().collect())
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    _ => Answer::Bool(true),
                };
                r = e.answer_choice(answer);
            }
            let c = e.committed();
            c.players[0].hand.len() > before
        };
        assert!(
            !fired("T-NOSAVE"),
            "a ＜Save＞ printer is buried under it, and that is the buried card's text"
        );
        assert!(fired("T-SAVETOP"), "the top prints ＜Save＞ in its own box");
        assert!(
            fired("T-SAVEINH"),
            "and in its own inherited box (§4-23-3) counts too"
        );
    }
}
