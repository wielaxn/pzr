use super::*;

fn tree(files: &[(&str, &str)]) -> XmlTree {
	let mut tree = XmlTree::default();
	files.iter().for_each(|(path, text)| tree.add(path, text));
	tree
}

/// A compact view of an element: `tag[attr=value ...]{text}(children)`.
fn show(element: &Element) -> String {
	let attributes: Vec<String> = element
		.attributes
		.iter()
		.map(|(k, v)| format!("{k}={v}"))
		.collect();
	let children: Vec<String> = element.children.iter().map(show).collect();
	let text = element.text.trim();
	format!(
		"{}[{}]{{{text}}}({})",
		element.tag,
		attributes.join(" "),
		children.join(",")
	)
}

fn resolved_text(files: &[(&str, &str)], path: &str) -> String {
	show(&tree(files).resolve(path).unwrap())
}

#[test]
fn an_extending_node_overrides_attributes_and_children_by_name_and_position() {
	let t = tree(&[
		(
			"set/base.xml",
			"<animNode a='1' b='2'><m_Name>Base</m_Name><m_Transitions><m_Target>A</m_Target></m_Transitions><m_Transitions><m_Target>B</m_Target></m_Transitions><e x_name='k'><v>1</v></e></animNode>",
		),
		(
			"set/state/child.xml",
			"<animNode x_extends='../base.xml' b='3' c='4'><m_Name>Child</m_Name><m_Transitions /><m_Transitions><m_Target>C</m_Target></m_Transitions><e x_name='k'><w>2</w></e><extra/></animNode>",
		),
	]);
	let node = t.resolved("set/state/child.xml").unwrap();
	let attributes: Vec<(&str, &str)> = node
		.attributes
		.iter()
		.map(|(k, v)| (k.as_str(), v.as_str()))
		.collect();
	assert_eq!(
		attributes,
		[
			("a", "1"),
			("b", "3"),
			("x_extends", "../base.xml"),
			("c", "4")
		]
	);
	assert_eq!(node.child("m_Name").unwrap().text, "Child");
	let targets: Vec<&str> = node
		.children
		.iter()
		.filter(|c| c.tag == "m_Transitions")
		.map(|c| c.child("m_Target").unwrap().text.as_str())
		.collect();
	assert_eq!(targets, ["A", "C"]);
	let e = node.child("e").unwrap();
	assert_eq!(
		e.children
			.iter()
			.map(|c| c.tag.as_str())
			.collect::<Vec<_>>(),
		["v", "w"]
	);
	assert_eq!(node.children.last().unwrap().tag, "extra");
}

#[test]
fn an_include_puts_the_included_children_first_when_the_root_tag_matches() {
	let t = tree(&[
		(
			"g/common.xml",
			"<transitions><transition><transitionTo>idle</transitionTo></transition></transitions>",
		),
		(
			"g/state/to.xml",
			"<transitions x_include='../common.xml'><transition><transitionTo>run</transitionTo></transition></transitions>",
		),
		("g/other.xml", "<other><x/></other>"),
		(
			"g/state/mismatch.xml",
			"<transitions x_include='../other.xml'><y/></transitions>",
		),
	]);
	let resolved = t.resolved("g/state/to.xml").unwrap();
	let targets: Vec<&str> = resolved
		.children
		.iter()
		.map(|c| c.child("transitionTo").unwrap().text.as_str())
		.collect();
	assert_eq!(targets, ["idle", "run"]);
	assert_eq!(
		t.resolved("g/state/mismatch.xml").unwrap().children.len(),
		1
	);
}

#[test]
fn x2_the_included_file_is_resolved_first_and_takes_part_in_the_extending_step() {
	// The street files of experiment E55: include first, then extend, the included file extends a third.
	let streets = [
		(
			"streets_base.xml",
			"<streets v='1'><street name='S1' width='5'/><street name='S2' width='5' x_name='two'/><street name='S3' width='5'/></streets>",
		),
		(
			"streets_inc_base.xml",
			"<streets v='1'><street name='I0' width='5'/></streets>",
		),
		(
			"streets_inc.xml",
			"<streets v='1' x_extends='streets_inc_base.xml'><street width='9'/><street name='I1' width='5'/></streets>",
		),
		(
			"streets.xml",
			"<streets v='1' x_include='streets_inc.xml' x_extends='streets_base.xml'><street width='7'/><street x_name='two' width='11'/><street name='S4' width='5'/></streets>",
		),
	];
	let t = tree(&streets);
	let resolved = t.resolve("streets.xml").unwrap();
	let streets: Vec<String> = resolved
		.children
		.iter()
		.map(|c| {
			format!(
				"{}/{}",
				c.attribute("name").unwrap_or("-"),
				c.attribute("width").unwrap()
			)
		})
		.collect();
	// Included first: [I0 (width 9), I1, own width-7, own 'two', S4]. By position they meet S1, S2, S3; 'two' then finds
	// S2 as already resolved to I1; S4 has no partner and goes last (experiment E55).
	assert_eq!(
		streets,
		["I0/9", "I1/11", "S3/7", "S4/5"].map(str::to_owned)
	);
}

#[test]
fn x1_files_are_named_by_relative_path_or_by_file_id() {
	let mut t = tree(&[
		("a/b/child.xml", "<n x_extends=' ../base.xml '><c/></n>"),
		("a/base.xml", "<n p='1'><b/></n>"),
		("other/by_id.xml", "<n q='2'><d/></n>"),
		("a/b/by_id.xml", "<n x_extends='11111111-aaaa'><c/></n>"),
		("a/b/unknown_id.xml", "<n x_extends='22222222-bbbb'/>"),
		("a/b/blank.xml", "<n x_extends='  ' z='1'><c/></n>"),
	]);
	t.set_file_ids(HashMap::from([(
		"11111111-aaaa".to_owned(),
		"other/by_id.xml".to_owned(),
	)]));
	assert_eq!(
		show(&t.resolve("a/b/child.xml").unwrap()),
		"n[p=1 x_extends= ../base.xml ]{}(b[]{}(),c[]{}())"
	);
	assert_eq!(
		show(&t.resolve("a/b/by_id.xml").unwrap()),
		"n[q=2 x_extends=11111111-aaaa]{}(d[]{}(),c[]{}())"
	);
	assert_eq!(
		t.resolve("a/b/unknown_id.xml"),
		Err(InheritError::Missing("a/b/22222222-bbbb".to_owned())),
		"an id the table lacks is a path relative to the file, which is not there"
	);
	assert_eq!(
		show(&t.resolve("a/b/blank.xml").unwrap()),
		"n[x_extends=   z=1]{}(c[]{}())",
		"a blank value names no file"
	);
}

#[test]
fn x3_text_is_dropped_and_attributes_keep_the_parents_order() {
	let result = resolved_text(
		&[
			("p.xml", "<n a='1' b='2'>parent text<k/></n>"),
			(
				"c.xml",
				"<n x_extends='p.xml' c='3' a='9'>  <m/>child text</n>",
			),
		],
		"c.xml",
	);
	assert_eq!(result, "n[a=9 b=2 x_extends=p.xml c=3]{}(k[]{}(),m[]{}())");
}

#[test]
fn x4_unnamed_children_match_by_position_and_named_children_by_name() {
	let result = resolved_text(
		&[
			(
				"p.xml",
				"<n><t v='p0'/><t v='p1' x_name='one'/><t v='p2'/><u v='u0'/></n>",
			),
			(
				"c.xml",
				// position 0 meets p0; position 1 meets the named p1 (a position finds named parents too); the name
				// 'one' then finds that same, already resolved element; p2 has no partner and stays; 'new' is appended.
				"<n x_extends='p.xml'><t w='c0'/><t w='c1'/><t x_name='one' z='c2'/><t x_name='new'/><u w='cu'/></n>",
			),
		],
		"c.xml",
	);
	assert_eq!(
		result,
		"n[x_extends=p.xml]{}(\
         t[v=p0 w=c0]{}(),\
         t[v=p1 x_name=one w=c1 z=c2]{}(),\
         t[v=p2]{}(),\
         u[v=u0 w=cu]{}(),\
         t[x_name=new]{}())"
	);
}

#[test]
fn x4_an_appended_child_can_be_found_by_a_later_child_of_the_same_name() {
	let result = resolved_text(
		&[
			("p.xml", "<n><t v='p'/></n>"),
			(
				"c.xml",
				"<n x_extends='p.xml'><t x_name='k' a='1'/><t x_name='k' b='2'/><t x_name='m'/></n>",
			),
		],
		"c.xml",
	);
	assert_eq!(
		result,
		"n[x_extends=p.xml]{}(t[v=p]{}(),t[x_name=k a=1 b=2]{}(),t[x_name=m]{}())"
	);
}

#[test]
fn x4_siblings_with_one_name_count_once_and_blank_names_are_positions() {
	let result = resolved_text(
		&[
			("p.xml", "<n><t v='0'/><t v='1'/></n>"),
			(
				"c.xml",
				// two 'k' count once, so the blank-named t is at position 1 and meets the parent's second t
				"<n x_extends='p.xml'><t x_name='k'/><t x_name='k'/><t x_name='  ' w='blank'/><t w='x'/></n>",
			),
		],
		"c.xml",
	);
	// The first 'k' has no partner and is appended; the second finds it; the blank-named t meets the parent's second t;
	// the last t is at position 2, which no parent has, and goes last.
	assert_eq!(
		result,
		"n[x_extends=p.xml]{}(t[v=0]{}(),t[v=1 x_name=   w=blank]{}(),t[x_name=k]{}(),t[w=x]{}())"
	);
}

#[test]
fn x5_a_text_only_element_replaces_the_matched_one_and_an_empty_element_inherits() {
	let result = resolved_text(
		&[
			(
				"p.xml",
				"<n><a p='1'><deep/></a><b>old</b><c q='2'><x/></c></n>",
			),
			(
				"c.xml",
				"<n x_extends='p.xml'><a>text</a><b></b><c>   </c></n>",
			),
		],
		"c.xml",
	);
	assert_eq!(
		result, "n[x_extends=p.xml]{}(a[]{text}(),b[]{}(),c[q=2]{}(x[]{}()))",
		"'a' is replaced whole; an empty 'b' and a blank 'c' resolve against the parent (text dropped)"
	);
}

#[test]
fn files_that_cannot_be_read_fail_every_file_that_names_them() {
	let t = tree(&[
		("base.xml", ""),
		("ext.xml", "<n x_extends='base.xml'/>"),
		("inc.xml", "<n x_include='base.xml'/>"),
		("gone.xml", "<n x_extends='nowhere.xml'/>"),
		("chain.xml", "<n x_extends='ext.xml'/>"),
	]);
	assert_eq!(t.unreadable.len(), 1);
	for file in ["ext.xml", "inc.xml", "chain.xml"] {
		assert_eq!(
			t.resolve(file),
			Err(InheritError::Unreadable("base.xml".to_owned())),
			"{file}"
		);
	}
	assert_eq!(
		t.resolve("gone.xml"),
		Err(InheritError::Missing("nowhere.xml".to_owned()))
	);
	assert_eq!(t.resolved("unknown.xml"), None);
}

#[test]
fn rings_of_files_and_very_long_chains_end() {
	let mut t = tree(&[
		("a.xml", "<n x_extends='b.xml'/>"),
		("b.xml", "<n x_include='a.xml'/>"),
		("self.xml", "<n x_extends='self.xml'/>"),
	]);
	assert!(matches!(t.resolve("a.xml"), Err(InheritError::Cycle(_))));
	assert!(matches!(t.resolve("self.xml"), Err(InheritError::Cycle(_))));
	for i in 0..200 {
		t.add(
			&format!("long{i}.xml"),
			&format!("<n x_extends='long{}.xml'/>", i + 1),
		);
	}
	t.add("long200.xml", "<n/>");
	assert!(matches!(
		t.resolve("long0.xml"),
		Err(InheritError::Cycle(_))
	));
	assert!(t.resolve("long190.xml").is_ok());
}

#[test]
fn malformed_text_is_listed_and_never_panics() {
	let t = tree(&[
		("empty.xml", ""),
		("open.xml", "<n><m>"),
		("text.xml", "not xml"),
		("deep.xml", &"<a>".repeat(100_000)),
		("fine.xml", "<n x_extends='open.xml'/>"),
	]);
	assert_eq!(t.unreadable.len(), 4);
	assert!(t.resolve("fine.xml").is_err());
}

#[test]
fn the_other_clips_of_a_node_are_read_from_text_or_from_a_named_child() {
	let node = tree(&[(
		"set/state/n.xml",
		"<animNode><m_Name>N</m_Name><m_AnimName>A</m_AnimName><m_AlternateAnims>B</m_AlternateAnims><m_AlternateAnims><m_AnimName>C</m_AnimName></m_AlternateAnims><m_AlternateAnims/></animNode>",
	)])
	.resolved("set/state/n.xml")
	.unwrap();
	let read = AnimNode::read(&node);
	assert_eq!(read.clip, "A");
	assert_eq!(read.alternate_clips, ["B", "C"]);
}
