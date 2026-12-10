import json,re,collections
E=json.load(open('/Volumes/Arbeit/bau/tmp/tgt_w26/luecken.json'))
B=json.load(open('/Volumes/Arbeit/bau/tmp/tgt_w26/bloecke.json'))
# U belegt unerreichbar, A Zugriff/Default/Messartefakt, O frueher offen, N neu. Handurteil nach Berichtstext.
def regel(s):  # "pfadende:zeile,zeile" oder "pfadende:*"
    d={}
    for t in s.split():
        p,z=t.rsplit(':',1)
        d[p]=None if z=='*' else {int(x) for x in z.split(',')}
    return d
U=regel("""imi_message_parser.rs:* flarm.rs:303,338 imi_protocol.rs:181,209 vl_logger.rs:* vl_vlapi2.rs:* vl_vlconv.rs:* anemoi.rs:*
condition_monitor/final_glide.rs:* condition_monitor/landable_reachable.rs:* condition_monitor/mod.rs:* condition_monitor/wind.rs:*
buffered_reader.rs:* input_defaults.rs:* abstract_airspace.rs:* warning_manager.rs:* contest_dijkstra.rs:358 retrospective.rs:*
trace_manager.rs:* triangle_contest.rs:* nav_dijkstra.rs:* airspace_route.rs:* astar.rs:* flat_triangle_fan.rs:* flat_triangle_fan_tree.rs:*
terrain.rs:* terrain_route.rs:137 aat_isoline_segment.rs:* abstract_task_factory.rs:388,508,526,772 ordered_task.rs:333,1274
ordered_task_point.rs:* task_advance.rs:* task_factory.rs:84 fai_triangle_point_validator.rs:* task_opt_target.rs:* trace.rs:*
radix_tree.rs:* radio_frequency.rs:* waypoints.rs:* a_flat_geo_point.rs:* geo_bounds.rs:* geo_clip.rs:* igc_parser.rs:* igc_writer.rs:*
airspace_xs.rs:* airspace_parser.rs:316 least_squares.rs:* line_reader.rs:* utf8.rs:* rtree_rs/src/lib.rs:* libcxx_algo.rs:*
buffer.rs:* intersection.rs:* libcxx_sort.rs:* terrain_core/src/map.rs:* tile.rs:* mapshape.rs:* metar_parser.rs:* rasp_store.rs:*""")
O=regel("""circling_computer.rs:* flying_computer.rs:* wind/measurement_list.rs:42 contest_dijkstra.rs:259,316 route_planner.rs:226
terrain_route.rs:193 isoline_crossing_finder.rs:* nmea/src/c_parse.rs:* airspace_parser.rs:373,406,508,845 verfolgung/src/cloud.rs:*""")
A=regel("""blackboard/src/blackboard_listener.rs:* device_blackboard.rs:* interface_blackboard.rs:* live_blackboard.rs:* rate_limited_blackboard_listener.rs:*
color.rs:* font_metric.rs:* auto_qnh.rs:* average_vario_computer.rs:17 cu_computer.rs:* ground_speed_computer.rs:18 thermal_base.rs:*
wind/measurement_list.rs:24,171 wind/store.rs:* protected_route_planner.rs:45,84 protected_task_manager.rs:42,71 route_planner_glue.rs:98,156,162
cailnav.rs:* free_vario.rs:* dump_port.rs:* nano_declare.rs:* port.rs:107 imi_out.rs:* input_config.rs:* input_events.rs:*
task_event_observer.rs:23,33 constraints.rs:* observation_zone_point.rs:* ordered_task.rs:1218 string_converter.rs:* airspace_warning_copy.rs:*
xml/node.rs:* infobox_settings.rs:147 map_settings.rs:* page_settings.rs:232 layout.rs:27 map_window_projection.rs:* projection_core/src/projection.rs:* window_projection.rs:*
aircraft_renderer.rs:209 label_block.rs:* trail_look.rs:* file_repository.rs:*""")
def trifft(d,f,l):
    for p,z in d.items():
        if (f==p or f.endswith('/'+p)) and (z is None or l in z): return True
    return False
erg=collections.defaultdict(collections.Counter); liste=collections.defaultdict(list)
for b in B:
    f,l=b['f'],b['l'][0]
    # A und O nach Zeile zuerst, dann U
    k='A' if trifft(A,f,l) else 'O' if trifft(O,f,l) else 'U' if trifft(U,f,l) else 'N'
    # layout.rs:27 meint nur projection_core
    if f=='infoboxen/src/layout.rs': k='N'
    erg[E[f]['crate']][k]+=len(b['l']); liste[(k,f)].append((b['l'],b['fn']))
for f,x in E.items():
    if 'reward' in f and x['v_tot']: erg[x['crate']]['N']+=len(x['v_tot']); liste[('N',f)].append(([len(x['v_tot'])],'(nicht geoeffnet, Anzahl)'))
Z=collections.Counter()
for x in E.values():
    c=x['crate']
    for s,q in (('z','zeilen'),('d','v_drv'),('o','v_own'),('t','v_tot')):
        v=x[q]; erg[c]['_'+s]+=v if isinstance(v,int) else len(v)
print('| Crate | Zeilen | verfehlt Diff | verfehlt Diff+Test | verfehlt alle Laeufe | belegt unerreichbar | Zugriff/Default/Artefakt | frueher offen | NEU/ungeklaert |')
print('|---|---|---|---|---|---|---|---|---|')
for c in sorted(erg):
    e=erg[c]; Z.update(e)
    assert e['U']+e['A']+e['O']+e['N']==e['_t'],(c,e)
    print('|',' | '.join(map(str,[c]+[e[k] for k in ('_z','_d','_o','_t','U','A','O','N')])),'|')
print('|',' | '.join(map(str,['SUMME']+[Z[k] for k in ('_z','_d','_o','_t','U','A','O','N')])),'|')
json.dump([[k,f,v] for (k,f),v in liste.items()],open('/Volumes/Arbeit/bau/tmp/tgt_w26/klassen.json','w'))
