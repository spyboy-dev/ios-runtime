//! ARKit classes: values held real as set. No AR session runs,
//! no camera is tracked and no body is detected.

/// An `ARAnchor`: name and identifier held real as set. No AR
/// session runs and nothing is tracked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARAnchor {
    name: String,
    identifier: String,
}

impl ARAnchor {
    pub fn new() -> Self { Self::default() }
    pub fn set_name(&mut self, value: &str) {
        self.name = value.to_string();
    }
    pub fn name(&self) -> &str { &self.name }
    pub fn set_identifier(&mut self, value: &str) {
        self.identifier = value.to_string();
    }
    pub fn identifier(&self) -> &str { &self.identifier }
    pub fn description(&self) -> String {
        format!("<ARAnchor: name={}>", self.name)
    }
}

/// An `ARBody2D`: skeleton joint count and tracked flag held real
/// as set. No body is detected and no skeleton is estimated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARBody2D {
    skeleton_joint_count: usize,
    tracked: bool,
}

impl ARBody2D {
    pub fn new() -> Self { Self::default() }
    pub fn set_skeleton_joint_count(&mut self, value: usize) {
        self.skeleton_joint_count = value;
    }
    pub fn skeleton_joint_count(&self) -> usize {
        self.skeleton_joint_count
    }
    pub fn set_tracked(&mut self, value: bool) {
        self.tracked = value;
    }
    pub fn tracked(&self) -> bool { self.tracked }
    pub fn description(&self) -> String {
        format!("<ARBody2D: skeleton_joint_count={}>",
            self.skeleton_joint_count)
    }
}


/// An `ARCamera`: tracking state and reason held real as set. No
/// camera is tracked and no frame is captured.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARCamera {
    tracking_state: i64,
    tracking_state_reason: i64,
}

impl ARCamera {
    pub fn new() -> Self { Self::default() }
    pub fn set_tracking_state(&mut self, value: i64) {
        self.tracking_state = value;
    }
    pub fn tracking_state(&self) -> i64 { self.tracking_state }
    pub fn set_tracking_state_reason(&mut self, value: i64) {
        self.tracking_state_reason = value;
    }
    pub fn tracking_state_reason(&self) -> i64 {
        self.tracking_state_reason
    }
    pub fn description(&self) -> String {
        format!("<ARCamera: tracking_state={}>", self.tracking_state)
    }
}

/// An `ARCollaborationData`: priority held real as set. No
/// collaboration data is sent or received.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARCollaborationData {
    priority: i64,
}

impl ARCollaborationData {
    pub fn new() -> Self { Self::default() }
    pub fn set_priority(&mut self, value: i64) {
        self.priority = value;
    }
    pub fn priority(&self) -> i64 { self.priority }
    pub fn description(&self) -> String {
        format!("<ARCollaborationData: priority={}>", self.priority)
    }
}


/// An `ARConfiguration`: world alignment and frame semantics held
/// real as set. No AR session runs and nothing is configured.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARConfiguration {
    world_alignment: i64,
    frame_semantics: i64,
}

impl ARConfiguration {
    pub fn new() -> Self { Self::default() }
    pub fn set_world_alignment(&mut self, value: i64) {
        self.world_alignment = value;
    }
    pub fn world_alignment(&self) -> i64 { self.world_alignment }
    pub fn set_frame_semantics(&mut self, value: i64) {
        self.frame_semantics = value;
    }
    pub fn frame_semantics(&self) -> i64 { self.frame_semantics }
    pub fn description(&self) -> String {
        format!("<ARConfiguration: world_alignment={}>",
            self.world_alignment)
    }
}

/// An `ARDepthData`: depth and confidence map handles held real
/// as set. No depth is captured and no map is produced.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARDepthData {
    depth_map: u64,
    confidence_map: u64,
}

impl ARDepthData {
    pub fn new() -> Self { Self::default() }
    pub fn set_depth_map(&mut self, value: u64) {
        self.depth_map = value;
    }
    pub fn depth_map(&self) -> u64 { self.depth_map }
    pub fn set_confidence_map(&mut self, value: u64) {
        self.confidence_map = value;
    }
    pub fn confidence_map(&self) -> u64 { self.confidence_map }
    pub fn description(&self) -> String {
        format!("<ARDepthData: depth_map={}>", self.depth_map)
    }
}

/// An `ARFaceGeometry`: vertex and triangle counts held real
/// as set. No face is tracked and no mesh is produced.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARFaceGeometry {
    vertex_count: i64,
    triangle_count: i64,
}

impl ARFaceGeometry {
    pub fn new() -> Self { Self::default() }
    pub fn set_vertex_count(&mut self, value: i64) {
        self.vertex_count = value;
    }
    pub fn vertex_count(&self) -> i64 { self.vertex_count }
    pub fn set_triangle_count(&mut self, value: i64) {
        self.triangle_count = value;
    }
    pub fn triangle_count(&self) -> i64 { self.triangle_count }
    pub fn description(&self) -> String {
        format!("<ARFaceGeometry: vertex_count={}>",
            self.vertex_count)
    }
}

/// An `ARFrame`: timestamp and world-mapping status held real
/// as set. No frame is captured and nothing is tracked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARFrame {
    timestamp: f64,
    world_mapping_status: i64,
}

impl ARFrame {
    pub fn new() -> Self { Self::default() }
    pub fn set_timestamp(&mut self, value: f64) {
        self.timestamp = value;
    }
    pub fn timestamp(&self) -> f64 { self.timestamp }
    pub fn set_world_mapping_status(&mut self, value: i64) {
        self.world_mapping_status = value;
    }
    pub fn world_mapping_status(&self) -> i64 {
        self.world_mapping_status
    }
    pub fn description(&self) -> String {
        format!("<ARFrame: timestamp={}>", self.timestamp)
    }
}

/// An `ARGeoTrackingStatus`: state and accuracy held real
/// as set. No geo tracking runs and no location is read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARGeoTrackingStatus {
    state: i64,
    accuracy: i64,
}

impl ARGeoTrackingStatus {
    pub fn new() -> Self { Self::default() }
    pub fn set_state(&mut self, value: i64) {
        self.state = value;
    }
    pub fn state(&self) -> i64 { self.state }
    pub fn set_accuracy(&mut self, value: i64) {
        self.accuracy = value;
    }
    pub fn accuracy(&self) -> i64 { self.accuracy }
    pub fn description(&self) -> String {
        format!("<ARGeoTrackingStatus: state={}>",
            self.state)
    }
}

/// An `ARGeometryElement`: count and bytes-per-index held real
/// as set. No mesh is built and no buffer is allocated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARGeometryElement {
    count: i64,
    bytes_per_index: i64,
}

impl ARGeometryElement {
    pub fn new() -> Self { Self::default() }
    pub fn set_count(&mut self, value: i64) {
        self.count = value;
    }
    pub fn count(&self) -> i64 { self.count }
    pub fn set_bytes_per_index(&mut self, value: i64) {
        self.bytes_per_index = value;
    }
    pub fn bytes_per_index(&self) -> i64 {
        self.bytes_per_index
    }
    pub fn description(&self) -> String {
        format!("<ARGeometryElement: count={}>", self.count)
    }
}

/// An `ARGeometrySource`: count and components-per-vector held
/// real as set. No mesh is built and no buffer is allocated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARGeometrySource {
    count: i64,
    components_per_vector: i64,
}

impl ARGeometrySource {
    pub fn new() -> Self { Self::default() }
    pub fn set_count(&mut self, value: i64) {
        self.count = value;
    }
    pub fn count(&self) -> i64 { self.count }
    pub fn set_components_per_vector(&mut self, value: i64) {
        self.components_per_vector = value;
    }
    pub fn components_per_vector(&self) -> i64 {
        self.components_per_vector
    }
    pub fn description(&self) -> String {
        format!("<ARGeometrySource: count={}>", self.count)
    }
}

/// An `ARHitTestResult`: type and distance held real as set.
/// No hit test runs and no ray is cast.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARHitTestResult {
    result_type: i64,
    distance: f64,
}

impl ARHitTestResult {
    pub fn new() -> Self { Self::default() }
    pub fn set_result_type(&mut self, value: i64) {
        self.result_type = value;
    }
    pub fn result_type(&self) -> i64 { self.result_type }
    pub fn set_distance(&mut self, value: f64) {
        self.distance = value;
    }
    pub fn distance(&self) -> f64 { self.distance }
    pub fn description(&self) -> String {
        format!("<ARHitTestResult: type={}>", self.result_type)
    }
}

/// An `ARLightEstimate`: ambient intensity and color temperature
/// held real as set. No light is estimated and no frame is read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARLightEstimate {
    ambient_intensity: f64,
    ambient_color_temperature: f64,
}

impl ARLightEstimate {
    pub fn new() -> Self { Self::default() }
    pub fn set_ambient_intensity(&mut self, value: f64) {
        self.ambient_intensity = value;
    }
    pub fn ambient_intensity(&self) -> f64 {
        self.ambient_intensity
    }
    pub fn set_ambient_color_temperature(&mut self, value: f64) {
        self.ambient_color_temperature = value;
    }
    pub fn ambient_color_temperature(&self) -> f64 {
        self.ambient_color_temperature
    }
    pub fn description(&self) -> String {
        format!("<ARLightEstimate: ambient_intensity={}>",
            self.ambient_intensity)
    }
}

/// An `ARMatteGenerator`: matte resolution and device handle held
/// real as set. No matte is generated and no depth is dilated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARMatteGenerator {
    matte_resolution: i64,
    device: u64,
}

impl ARMatteGenerator {
    pub fn new() -> Self { Self::default() }
    pub fn set_matte_resolution(&mut self, value: i64) {
        self.matte_resolution = value;
    }
    pub fn matte_resolution(&self) -> i64 {
        self.matte_resolution
    }
    pub fn set_device(&mut self, value: u64) {
        self.device = value;
    }
    pub fn device(&self) -> u64 { self.device }
    pub fn description(&self) -> String {
        format!("<ARMatteGenerator: matte_resolution={}>",
            self.matte_resolution)
    }
}

/// An `ARMeshGeometry`: vertices, normals, faces and classification
/// handles held real as set. No mesh is built or classified.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARMeshGeometry {
    vertices: u64,
    normals: u64,
    faces: u64,
    classification: u64,
}

impl ARMeshGeometry {
    pub fn new() -> Self { Self::default() }
    pub fn set_vertices(&mut self, value: u64) { self.vertices = value; }
    pub fn vertices(&self) -> u64 { self.vertices }
    pub fn set_normals(&mut self, value: u64) { self.normals = value; }
    pub fn normals(&self) -> u64 { self.normals }
    pub fn set_faces(&mut self, value: u64) { self.faces = value; }
    pub fn faces(&self) -> u64 { self.faces }
    pub fn set_classification(&mut self, value: u64) {
        self.classification = value;
    }
    pub fn classification(&self) -> u64 { self.classification }
    pub fn description(&self) -> String {
        format!("<ARMeshGeometry: vertices={}>", self.vertices)
    }
}

/// An `ARPlaneExtent`: width, height and rotation on the Y axis
/// held real as set. No plane is detected or tracked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARPlaneExtent {
    width: f64,
    height: f64,
    rotation_on_y_axis: f64,
}

impl ARPlaneExtent {
    pub fn new() -> Self { Self::default() }
    pub fn set_width(&mut self, value: f64) { self.width = value; }
    pub fn width(&self) -> f64 { self.width }
    pub fn set_height(&mut self, value: f64) { self.height = value; }
    pub fn height(&self) -> f64 { self.height }
    pub fn set_rotation_on_y_axis(&mut self, value: f64) {
        self.rotation_on_y_axis = value;
    }
    pub fn rotation_on_y_axis(&self) -> f64 { self.rotation_on_y_axis }
    pub fn description(&self) -> String {
        format!("<ARPlaneExtent: width={}>", self.width)
    }
}

/// An `ARPlaneGeometry`: vertex/boundary/texture/triangle counts and
/// buffer handles held real as set. No plane geometry is built.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARPlaneGeometry {
    vertex_count: u64,
    vertices: u64,
    boundary_vertex_count: u64,
    boundary_vertices: u64,
    texture_coordinate_count: u64,
    texture_coordinates: u64,
    triangle_count: u64,
    triangle_indices: u64,
}

impl ARPlaneGeometry {
    pub fn new() -> Self { Self::default() }
    pub fn set_vertex_count(&mut self, value: u64) { self.vertex_count = value; }
    pub fn vertex_count(&self) -> u64 { self.vertex_count }
    pub fn set_vertices(&mut self, value: u64) { self.vertices = value; }
    pub fn vertices(&self) -> u64 { self.vertices }
    pub fn set_boundary_vertex_count(&mut self, value: u64) {
        self.boundary_vertex_count = value;
    }
    pub fn boundary_vertex_count(&self) -> u64 { self.boundary_vertex_count }
    pub fn set_boundary_vertices(&mut self, value: u64) {
        self.boundary_vertices = value;
    }
    pub fn boundary_vertices(&self) -> u64 { self.boundary_vertices }
    pub fn set_texture_coordinate_count(&mut self, value: u64) {
        self.texture_coordinate_count = value;
    }
    pub fn texture_coordinate_count(&self) -> u64 {
        self.texture_coordinate_count
    }
    pub fn set_texture_coordinates(&mut self, value: u64) {
        self.texture_coordinates = value;
    }
    pub fn texture_coordinates(&self) -> u64 { self.texture_coordinates }
    pub fn set_triangle_count(&mut self, value: u64) {
        self.triangle_count = value;
    }
    pub fn triangle_count(&self) -> u64 { self.triangle_count }
    pub fn set_triangle_indices(&mut self, value: u64) {
        self.triangle_indices = value;
    }
    pub fn triangle_indices(&self) -> u64 { self.triangle_indices }
    pub fn description(&self) -> String {
        format!("<ARPlaneGeometry: vertexCount={}>", self.vertex_count)
    }
}

/// An `ARPointCloud`: count and points/identifiers handles held real
/// as set. No feature points are detected or tracked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARPointCloud {
    count: u64,
    points: u64,
    identifiers: u64,
}

impl ARPointCloud {
    pub fn new() -> Self { Self::default() }
    pub fn set_count(&mut self, value: u64) { self.count = value; }
    pub fn count(&self) -> u64 { self.count }
    pub fn set_points(&mut self, value: u64) { self.points = value; }
    pub fn points(&self) -> u64 { self.points }
    pub fn set_identifiers(&mut self, value: u64) { self.identifiers = value; }
    pub fn identifiers(&self) -> u64 { self.identifiers }
    pub fn description(&self) -> String {
        format!("<ARPointCloud: count={}>", self.count)
    }
}

/// An `ARQuickLookPreviewItem`: file/canonical URL handles and
/// content-scaling flag held real as set. No preview is shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ARQuickLookPreviewItem {
    file_url: u64,
    canonical_web_page_url: u64,
    allows_content_scaling: bool,
}

impl ARQuickLookPreviewItem {
    pub fn new() -> Self { Self::default() }
    pub fn set_file_url(&mut self, value: u64) { self.file_url = value; }
    pub fn file_url(&self) -> u64 { self.file_url }
    pub fn set_canonical_web_page_url(&mut self, value: u64) {
        self.canonical_web_page_url = value;
    }
    pub fn canonical_web_page_url(&self) -> u64 {
        self.canonical_web_page_url
    }
    pub fn set_allows_content_scaling(&mut self, value: bool) {
        self.allows_content_scaling = value;
    }
    pub fn allows_content_scaling(&self) -> bool {
        self.allows_content_scaling
    }
    pub fn description(&self) -> String {
        format!("<ARQuickLookPreviewItem: allowsContentScaling={}>",
            self.allows_content_scaling)
    }
}

/// An `ARRaycastQuery`: origin/direction vectors and target/
/// alignment values held real as set. No raycast is run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARRaycastQuery {
    origin: [f32; 3],
    direction: [f32; 3],
    target: i64,
    target_alignment: i64,
}

impl ARRaycastQuery {
    pub fn new() -> Self { Self::default() }
    pub fn set_origin(&mut self, value: [f32; 3]) { self.origin = value; }
    pub fn origin(&self) -> [f32; 3] { self.origin }
    pub fn set_direction(&mut self, value: [f32; 3]) {
        self.direction = value;
    }
    pub fn direction(&self) -> [f32; 3] { self.direction }
    pub fn set_target(&mut self, value: i64) { self.target = value; }
    pub fn target(&self) -> i64 { self.target }
    pub fn set_target_alignment(&mut self, value: i64) {
        self.target_alignment = value;
    }
    pub fn target_alignment(&self) -> i64 { self.target_alignment }
    pub fn description(&self) -> String {
        format!("<ARRaycastQuery: target={}>", self.target)
    }
}

/// An `ARRaycastResult`: anchor handle, target/alignment values
/// and world transform held real as set. No raycast is run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARRaycastResult {
    anchor: u64,
    target: i64,
    target_alignment: i64,
    world_transform: [f32; 16],
}

impl ARRaycastResult {
    pub fn new() -> Self { Self::default() }
    pub fn set_anchor(&mut self, value: u64) { self.anchor = value; }
    pub fn anchor(&self) -> u64 { self.anchor }
    pub fn set_target(&mut self, value: i64) { self.target = value; }
    pub fn target(&self) -> i64 { self.target }
    pub fn set_target_alignment(&mut self, value: i64) {
        self.target_alignment = value;
    }
    pub fn target_alignment(&self) -> i64 { self.target_alignment }
    pub fn set_world_transform(&mut self, value: [f32; 16]) {
        self.world_transform = value;
    }
    pub fn world_transform(&self) -> [f32; 16] { self.world_transform }
    pub fn description(&self) -> String {
        format!("<ARRaycastResult: target={}>", self.target)
    }
}

/// An `ARReferenceImage`: image/name/group handles, orientation
/// and physical width/size held real as set. No image is tracked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARReferenceImage {
    image: u64,
    orientation: i64,
    physical_width: f64,
    physical_size: [f64; 2],
    name: u64,
    resource_group_name: u64,
}

impl ARReferenceImage {
    pub fn new() -> Self { Self::default() }
    pub fn set_image(&mut self, value: u64) { self.image = value; }
    pub fn image(&self) -> u64 { self.image }
    pub fn set_orientation(&mut self, value: i64) {
        self.orientation = value;
    }
    pub fn orientation(&self) -> i64 { self.orientation }
    pub fn set_physical_width(&mut self, value: f64) {
        self.physical_width = value;
    }
    pub fn physical_width(&self) -> f64 { self.physical_width }
    pub fn set_physical_size(&mut self, value: [f64; 2]) {
        self.physical_size = value;
    }
    pub fn physical_size(&self) -> [f64; 2] { self.physical_size }
    pub fn set_name(&mut self, value: u64) { self.name = value; }
    pub fn name(&self) -> u64 { self.name }
    pub fn set_resource_group_name(&mut self, value: u64) {
        self.resource_group_name = value;
    }
    pub fn resource_group_name(&self) -> u64 { self.resource_group_name }
    pub fn description(&self) -> String {
        format!("<ARReferenceImage: physicalWidth={}>",
            self.physical_width)
    }
}

/// An `ARReferenceObject`: name/group/feature-points/usdz handles,
/// center/extent vectors and scale held real as set. No object
/// is scanned or tracked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARReferenceObject {
    name: u64,
    resource_group_name: u64,
    center: [f32; 3],
    extent: [f32; 3],
    scale: f32,
    raw_feature_points: u64,
    usdz_file: u64,
}

impl ARReferenceObject {
    pub fn new() -> Self { Self::default() }
    pub fn set_name(&mut self, value: u64) { self.name = value; }
    pub fn name(&self) -> u64 { self.name }
    pub fn set_resource_group_name(&mut self, value: u64) { self.resource_group_name = value; }
    pub fn resource_group_name(&self) -> u64 { self.resource_group_name }
    pub fn set_center(&mut self, value: [f32; 3]) { self.center = value; }
    pub fn center(&self) -> [f32; 3] { self.center }
    pub fn set_extent(&mut self, value: [f32; 3]) { self.extent = value; }
    pub fn extent(&self) -> [f32; 3] { self.extent }
    pub fn set_scale(&mut self, value: f32) { self.scale = value; }
    pub fn scale(&self) -> f32 { self.scale }
    pub fn set_raw_feature_points(&mut self, value: u64) { self.raw_feature_points = value; }
    pub fn raw_feature_points(&self) -> u64 { self.raw_feature_points }
    pub fn set_usdz_file(&mut self, value: u64) { self.usdz_file = value; }
    pub fn usdz_file(&self) -> u64 { self.usdz_file }
    pub fn description(&self) -> String {
        format!("<ARReferenceObject: scale={}>", self.scale)
    }
}

/// An `ARSession`: delegate/queue/configuration/frame/identifier
/// handles and view rotation angle held real as set. No session
/// is run and no frame is captured.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARSession {
    delegate: u64,
    delegate_queue: u64,
    configuration: u64,
    current_frame: u64,
    identifier: u64,
    view_rotation_angle: f64,
}

impl ARSession {
    pub fn new() -> Self { Self::default() }
    pub fn set_delegate(&mut self, value: u64) { self.delegate = value; }
    pub fn delegate(&self) -> u64 { self.delegate }
    pub fn set_delegate_queue(&mut self, value: u64) { self.delegate_queue = value; }
    pub fn delegate_queue(&self) -> u64 { self.delegate_queue }
    pub fn set_configuration(&mut self, value: u64) { self.configuration = value; }
    pub fn configuration(&self) -> u64 { self.configuration }
    pub fn set_current_frame(&mut self, value: u64) { self.current_frame = value; }
    pub fn current_frame(&self) -> u64 { self.current_frame }
    pub fn set_identifier(&mut self, value: u64) { self.identifier = value; }
    pub fn identifier(&self) -> u64 { self.identifier }
    pub fn set_view_rotation_angle(&mut self, value: f64) { self.view_rotation_angle = value; }
    pub fn view_rotation_angle(&self) -> f64 { self.view_rotation_angle }
    pub fn description(&self) -> String {
        format!("<ARSession: view_rotation_angle={}>", self.view_rotation_angle)
    }
}

/// An `ARSkeleton`: definition handle and joint count held real
/// as set. No body is tracked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARSkeleton {
    definition: u64,
    joint_count: i64,
}

impl ARSkeleton {
    pub fn new() -> Self { Self::default() }
    pub fn set_definition(&mut self, value: u64) { self.definition = value; }
    pub fn definition(&self) -> u64 { self.definition }
    pub fn set_joint_count(&mut self, value: i64) { self.joint_count = value; }
    pub fn joint_count(&self) -> i64 { self.joint_count }
    pub fn description(&self) -> String {
        format!("<ARSkeleton: joint_count={}>", self.joint_count)
    }
}

/// An `ARSkeletonDefinition`: joint count and joint-names/
/// parent-indices handles held real as set. No skeleton is built.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARSkeletonDefinition {
    joint_count: i64,
    joint_names: u64,
    parent_indices: u64,
}

impl ARSkeletonDefinition {
    pub fn new() -> Self { Self::default() }
    pub fn set_joint_count(&mut self, value: i64) { self.joint_count = value; }
    pub fn joint_count(&self) -> i64 { self.joint_count }
    pub fn set_joint_names(&mut self, value: u64) { self.joint_names = value; }
    pub fn joint_names(&self) -> u64 { self.joint_names }
    pub fn set_parent_indices(&mut self, value: u64) { self.parent_indices = value; }
    pub fn parent_indices(&self) -> u64 { self.parent_indices }
    pub fn description(&self) -> String {
        format!("<ARSkeletonDefinition: joint_count={}>", self.joint_count)
    }
}

/// An `ARTrackedRaycast`: tracking flag and update-handler handle
/// held real as set; stopTracking clears the flag. No raycast
/// is run or tracked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARTrackedRaycast {
    tracking: bool,
    update_handler: u64,
}

impl ARTrackedRaycast {
    pub fn new() -> Self { Self::default() }
    pub fn set_tracking(&mut self, value: bool) { self.tracking = value; }
    pub fn tracking(&self) -> bool { self.tracking }
    pub fn set_update_handler(&mut self, value: u64) { self.update_handler = value; }
    pub fn update_handler(&self) -> u64 { self.update_handler }
    pub fn is_tracking(&self) -> bool { self.tracking }
    pub fn stop_tracking(&mut self) { self.tracking = false; }
    pub fn description(&self) -> String {
        format!("<ARTrackedRaycast: tracking={}>", self.tracking)
    }
}

/// An `ARVideoFormat`: capture device position/type, frames per
/// second, image resolution and recommended/HDR flags held real
/// as set. No capture format is selected.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARVideoFormat {
    capture_device_position: i64,
    capture_device_type: i64,
    frames_per_second: i64,
    image_resolution: [f64; 2],
    recommended_for_high_resolution_frame_capturing: bool,
    video_hdr_supported: bool,
}

impl ARVideoFormat {
    pub fn new() -> Self { Self::default() }
    pub fn set_capture_device_position(&mut self, value: i64) { self.capture_device_position = value; }
    pub fn capture_device_position(&self) -> i64 { self.capture_device_position }
    pub fn set_capture_device_type(&mut self, value: i64) { self.capture_device_type = value; }
    pub fn capture_device_type(&self) -> i64 { self.capture_device_type }
    pub fn set_frames_per_second(&mut self, value: i64) { self.frames_per_second = value; }
    pub fn frames_per_second(&self) -> i64 { self.frames_per_second }
    pub fn set_image_resolution(&mut self, value: [f64; 2]) { self.image_resolution = value; }
    pub fn image_resolution(&self) -> [f64; 2] { self.image_resolution }
    pub fn set_recommended_for_high_resolution_frame_capturing(&mut self, value: bool) { self.recommended_for_high_resolution_frame_capturing = value; }
    pub fn recommended_for_high_resolution_frame_capturing(&self) -> bool { self.recommended_for_high_resolution_frame_capturing }
    pub fn set_video_hdr_supported(&mut self, value: bool) { self.video_hdr_supported = value; }
    pub fn video_hdr_supported(&self) -> bool { self.video_hdr_supported }
    pub fn is_recommended_for_high_resolution_frame_capturing(&self) -> bool {
        self.recommended_for_high_resolution_frame_capturing
    }
    pub fn is_video_hdr_supported(&self) -> bool { self.video_hdr_supported }
    pub fn description(&self) -> String {
        format!("<ARVideoFormat: frames_per_second={}>", self.frames_per_second)
    }
}


/// An `ARWorldMap`: anchors/raw-feature-points handles and
/// center/extent vectors held real as set. No world map is
/// captured, saved or relocalized.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ARWorldMap {
    anchors: u64,
    center: [f32; 3],
    extent: [f32; 3],
    raw_feature_points: u64,
}

impl ARWorldMap {
    pub fn new() -> Self { Self::default() }
    pub fn set_anchors(&mut self, value: u64) { self.anchors = value; }
    pub fn anchors(&self) -> u64 { self.anchors }
    pub fn set_center(&mut self, value: [f32; 3]) { self.center = value; }
    pub fn center(&self) -> [f32; 3] { self.center }
    pub fn set_extent(&mut self, value: [f32; 3]) { self.extent = value; }
    pub fn extent(&self) -> [f32; 3] { self.extent }
    pub fn set_raw_feature_points(&mut self, value: u64) { self.raw_feature_points = value; }
    pub fn raw_feature_points(&self) -> u64 { self.raw_feature_points }
    pub fn description(&self) -> String {
        format!("<ARWorldMap: anchors={}>", self.anchors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchor_and_body_hold_real_values() {
        let mut anchor = ARAnchor::new();
        assert_eq!(anchor.name(), "");
        assert_eq!(anchor.identifier(), "");
        anchor.set_name("gate-anchor");
        assert_eq!(anchor.name(), "gate-anchor");
        anchor.set_identifier("11111111-2222-3333-4444-555555555555");
        assert_eq!(anchor.identifier().len(), 36);
        assert!(anchor.description().contains("ARAnchor"));

        let mut body = ARBody2D::new();
        assert_eq!(body.skeleton_joint_count(), 0);
        assert!(!body.tracked());
        body.set_skeleton_joint_count(17);
        assert_eq!(body.skeleton_joint_count(), 17);
        body.set_tracked(true);
        assert!(body.tracked());
        assert!(body.description().contains("ARBody2D"));
    }

    #[test]
    fn camera_and_collaboration_hold_real_values() {
        let mut camera = ARCamera::new();
        assert_eq!(camera.tracking_state(), 0);
        assert_eq!(camera.tracking_state_reason(), 0);
        camera.set_tracking_state(2);
        assert_eq!(camera.tracking_state(), 2);
        camera.set_tracking_state_reason(3);
        assert_eq!(camera.tracking_state_reason(), 3);
        assert!(camera.description().contains("ARCamera"));

        let mut data = ARCollaborationData::new();
        assert_eq!(data.priority(), 0);
        data.set_priority(3);
        assert_eq!(data.priority(), 3);
        assert!(data.description().contains("ARCollaborationData"));
    }

    #[test]
    fn configuration_and_depth_hold_real_values() {
        let mut config = ARConfiguration::new();
        assert_eq!(config.world_alignment(), 0);
        assert_eq!(config.frame_semantics(), 0);
        config.set_world_alignment(1);
        assert_eq!(config.world_alignment(), 1);
        config.set_frame_semantics(32);
        assert_eq!(config.frame_semantics(), 32);
        assert!(config.description().contains("ARConfiguration"));

        let mut depth = ARDepthData::new();
        assert_eq!(depth.depth_map(), 0);
        assert_eq!(depth.confidence_map(), 0);
        depth.set_depth_map(7);
        assert_eq!(depth.depth_map(), 7);
        depth.set_confidence_map(9);
        assert_eq!(depth.confidence_map(), 9);
        assert!(depth.description().contains("ARDepthData"));
    }

    #[test]
    fn face_geometry_and_frame_hold_real_values() {
        let mut geometry = ARFaceGeometry::new();
        assert_eq!(geometry.vertex_count(), 0);
        assert_eq!(geometry.triangle_count(), 0);
        geometry.set_vertex_count(1220);
        assert_eq!(geometry.vertex_count(), 1220);
        geometry.set_triangle_count(2304);
        assert_eq!(geometry.triangle_count(), 2304);
        assert!(geometry.description().contains("ARFaceGeometry"));

        let mut frame = ARFrame::new();
        assert_eq!(frame.timestamp(), 0.0);
        assert_eq!(frame.world_mapping_status(), 0);
        frame.set_timestamp(12.5);
        assert_eq!(frame.timestamp(), 12.5);
        frame.set_world_mapping_status(2);
        assert_eq!(frame.world_mapping_status(), 2);
        assert!(frame.description().contains("ARFrame"));
    }

    #[test]
    fn geo_tracking_status_and_geometry_element_hold_real_values() {
        let mut status = ARGeoTrackingStatus::new();
        assert_eq!(status.state(), 0);
        assert_eq!(status.accuracy(), 0);
        status.set_state(3);
        assert_eq!(status.state(), 3);
        status.set_accuracy(2);
        assert_eq!(status.accuracy(), 2);
        assert!(status.description().contains("ARGeoTrackingStatus"));

        let mut element = ARGeometryElement::new();
        assert_eq!(element.count(), 0);
        assert_eq!(element.bytes_per_index(), 0);
        element.set_count(2304);
        assert_eq!(element.count(), 2304);
        element.set_bytes_per_index(4);
        assert_eq!(element.bytes_per_index(), 4);
        assert!(element.description().contains("ARGeometryElement"));
    }

    #[test]
    fn geometry_source_and_hit_test_result_hold_real_values() {
        let mut source = ARGeometrySource::new();
        assert_eq!(source.count(), 0);
        assert_eq!(source.components_per_vector(), 0);
        source.set_count(1225);
        assert_eq!(source.count(), 1225);
        source.set_components_per_vector(3);
        assert_eq!(source.components_per_vector(), 3);
        assert!(source.description().contains("ARGeometrySource"));

        let mut result = ARHitTestResult::new();
        assert_eq!(result.result_type(), 0);
        assert_eq!(result.distance(), 0.0);
        result.set_result_type(4);
        assert_eq!(result.result_type(), 4);
        result.set_distance(1.75);
        assert_eq!(result.distance(), 1.75);
        assert!(result.description().contains("ARHitTestResult"));
    }

    #[test]
    fn light_estimate_and_matte_generator_hold_real_values() {
        let mut estimate = ARLightEstimate::new();
        assert_eq!(estimate.ambient_intensity(), 0.0);
        assert_eq!(estimate.ambient_color_temperature(), 0.0);
        estimate.set_ambient_intensity(850.0);
        assert_eq!(estimate.ambient_intensity(), 850.0);
        estimate.set_ambient_color_temperature(6500.0);
        assert_eq!(estimate.ambient_color_temperature(), 6500.0);
        assert!(estimate.description().contains("ARLightEstimate"));

        let mut generator = ARMatteGenerator::new();
        assert_eq!(generator.matte_resolution(), 0);
        assert_eq!(generator.device(), 0);
        generator.set_matte_resolution(1);
        assert_eq!(generator.matte_resolution(), 1);
        generator.set_device(7);
        assert_eq!(generator.device(), 7);
        assert!(generator.description().contains("ARMatteGenerator"));
    }

    #[test]
    fn mesh_geometry_and_plane_extent_hold_real_values() {
        let mut mesh = ARMeshGeometry::new();
        assert_eq!(mesh.vertices(), 0);
        assert_eq!(mesh.normals(), 0);
        assert_eq!(mesh.faces(), 0);
        assert_eq!(mesh.classification(), 0);
        mesh.set_vertices(11);
        assert_eq!(mesh.vertices(), 11);
        mesh.set_normals(12);
        assert_eq!(mesh.normals(), 12);
        mesh.set_faces(13);
        assert_eq!(mesh.faces(), 13);
        mesh.set_classification(14);
        assert_eq!(mesh.classification(), 14);
        assert!(mesh.description().contains("ARMeshGeometry"));

        let mut extent = ARPlaneExtent::new();
        assert_eq!(extent.width(), 0.0);
        assert_eq!(extent.height(), 0.0);
        assert_eq!(extent.rotation_on_y_axis(), 0.0);
        extent.set_width(1.5);
        assert_eq!(extent.width(), 1.5);
        extent.set_height(2.5);
        assert_eq!(extent.height(), 2.5);
        extent.set_rotation_on_y_axis(0.75);
        assert_eq!(extent.rotation_on_y_axis(), 0.75);
        assert!(extent.description().contains("ARPlaneExtent"));
    }

    #[test]
    fn plane_geometry_and_point_cloud_hold_real_values() {
        let mut geometry = ARPlaneGeometry::new();
        assert_eq!(geometry.vertex_count(), 0);
        assert_eq!(geometry.vertices(), 0);
        assert_eq!(geometry.boundary_vertex_count(), 0);
        assert_eq!(geometry.boundary_vertices(), 0);
        assert_eq!(geometry.texture_coordinate_count(), 0);
        assert_eq!(geometry.texture_coordinates(), 0);
        assert_eq!(geometry.triangle_count(), 0);
        assert_eq!(geometry.triangle_indices(), 0);
        geometry.set_vertex_count(11);
        assert_eq!(geometry.vertex_count(), 11);
        geometry.set_vertices(12);
        assert_eq!(geometry.vertices(), 12);
        geometry.set_boundary_vertex_count(13);
        assert_eq!(geometry.boundary_vertex_count(), 13);
        geometry.set_boundary_vertices(14);
        assert_eq!(geometry.boundary_vertices(), 14);
        geometry.set_texture_coordinate_count(15);
        assert_eq!(geometry.texture_coordinate_count(), 15);
        geometry.set_texture_coordinates(16);
        assert_eq!(geometry.texture_coordinates(), 16);
        geometry.set_triangle_count(17);
        assert_eq!(geometry.triangle_count(), 17);
        geometry.set_triangle_indices(18);
        assert_eq!(geometry.triangle_indices(), 18);
        assert!(geometry.description().contains("ARPlaneGeometry"));

        let mut cloud = ARPointCloud::new();
        assert_eq!(cloud.count(), 0);
        assert_eq!(cloud.points(), 0);
        assert_eq!(cloud.identifiers(), 0);
        cloud.set_count(21);
        assert_eq!(cloud.count(), 21);
        cloud.set_points(22);
        assert_eq!(cloud.points(), 22);
        cloud.set_identifiers(23);
        assert_eq!(cloud.identifiers(), 23);
        assert!(cloud.description().contains("ARPointCloud"));
    }
    #[test]
    fn quick_look_preview_item_and_raycast_query_hold_real_values() {
        let mut item = ARQuickLookPreviewItem::new();
        assert_eq!(item.file_url(), 0);
        assert_eq!(item.canonical_web_page_url(), 0);
        assert!(!item.allows_content_scaling());
        item.set_file_url(11);
        assert_eq!(item.file_url(), 11);
        item.set_canonical_web_page_url(12);
        assert_eq!(item.canonical_web_page_url(), 12);
        item.set_allows_content_scaling(true);
        assert!(item.allows_content_scaling());
        assert!(item.description().contains("ARQuickLookPreviewItem"));

        let mut query = ARRaycastQuery::new();
        assert_eq!(query.origin(), [0.0, 0.0, 0.0]);
        assert_eq!(query.direction(), [0.0, 0.0, 0.0]);
        assert_eq!(query.target(), 0);
        assert_eq!(query.target_alignment(), 0);
        query.set_origin([1.0, 2.0, 3.0]);
        assert_eq!(query.origin(), [1.0, 2.0, 3.0]);
        query.set_direction([0.0, 0.0, -1.0]);
        assert_eq!(query.direction(), [0.0, 0.0, -1.0]);
        query.set_target(2);
        assert_eq!(query.target(), 2);
        query.set_target_alignment(1);
        assert_eq!(query.target_alignment(), 1);
        assert!(query.description().contains("ARRaycastQuery"));
    }

    #[test]
    fn raycast_result_and_reference_image_hold_real_values() {
        let mut result = ARRaycastResult::new();
        assert_eq!(result.anchor(), 0);
        assert_eq!(result.target(), 0);
        assert_eq!(result.target_alignment(), 0);
        assert_eq!(result.world_transform(), [0.0; 16]);
        result.set_anchor(11);
        assert_eq!(result.anchor(), 11);
        result.set_target(2);
        assert_eq!(result.target(), 2);
        result.set_target_alignment(1);
        assert_eq!(result.target_alignment(), 1);
        let mut transform = [0.0f32; 16];
        transform[0] = 1.0;
        transform[12] = 4.0;
        result.set_world_transform(transform);
        assert_eq!(result.world_transform(), transform);
        assert!(result.description().contains("ARRaycastResult"));

        let mut image = ARReferenceImage::new();
        assert_eq!(image.image(), 0);
        assert_eq!(image.orientation(), 0);
        assert_eq!(image.physical_width(), 0.0);
        assert_eq!(image.physical_size(), [0.0, 0.0]);
        assert_eq!(image.name(), 0);
        assert_eq!(image.resource_group_name(), 0);
        image.set_image(21);
        assert_eq!(image.image(), 21);
        image.set_orientation(1);
        assert_eq!(image.orientation(), 1);
        image.set_physical_width(0.2);
        assert_eq!(image.physical_width(), 0.2);
        image.set_physical_size([0.2, 0.3]);
        assert_eq!(image.physical_size(), [0.2, 0.3]);
        image.set_name(22);
        assert_eq!(image.name(), 22);
        image.set_resource_group_name(23);
        assert_eq!(image.resource_group_name(), 23);
        assert!(image.description().contains("ARReferenceImage"));
    }

    #[test]
    fn reference_object_and_session_hold_real_values() {
        let mut subject = ARReferenceObject::new();
        assert_eq!(subject.name(), 0);
        assert_eq!(subject.resource_group_name(), 0);
        assert_eq!(subject.center(), [0.0; 3]);
        assert_eq!(subject.extent(), [0.0; 3]);
        assert_eq!(subject.scale(), 0.0);
        assert_eq!(subject.raw_feature_points(), 0);
        assert_eq!(subject.usdz_file(), 0);
        subject.set_name(11);
        assert_eq!(subject.name(), 11);
        subject.set_resource_group_name(21);
        assert_eq!(subject.resource_group_name(), 21);
        subject.set_center([1.0, 2.0, 3.0]);
        assert_eq!(subject.center(), [1.0, 2.0, 3.0]);
        subject.set_extent([1.0, 2.0, 3.0]);
        assert_eq!(subject.extent(), [1.0, 2.0, 3.0]);
        subject.set_scale(1.5);
        assert_eq!(subject.scale(), 1.5);
        subject.set_raw_feature_points(61);
        assert_eq!(subject.raw_feature_points(), 61);
        subject.set_usdz_file(71);
        assert_eq!(subject.usdz_file(), 71);
        assert!(subject.description().contains("ARReferenceObject"));

        let mut other = ARSession::new();
        assert_eq!(other.delegate(), 0);
        assert_eq!(other.delegate_queue(), 0);
        assert_eq!(other.configuration(), 0);
        assert_eq!(other.current_frame(), 0);
        assert_eq!(other.identifier(), 0);
        assert_eq!(other.view_rotation_angle(), 0.0);
        other.set_delegate(11);
        assert_eq!(other.delegate(), 11);
        other.set_delegate_queue(21);
        assert_eq!(other.delegate_queue(), 21);
        other.set_configuration(31);
        assert_eq!(other.configuration(), 31);
        other.set_current_frame(41);
        assert_eq!(other.current_frame(), 41);
        other.set_identifier(51);
        assert_eq!(other.identifier(), 51);
        other.set_view_rotation_angle(0.5);
        assert_eq!(other.view_rotation_angle(), 0.5);
        assert!(other.description().contains("ARSession"));
    }

    #[test]
    fn skeleton_and_skeleton_definition_hold_real_values() {
        let mut subject = ARSkeleton::new();
        assert_eq!(subject.definition(), 0);
        assert_eq!(subject.joint_count(), 0);
        subject.set_definition(11);
        assert_eq!(subject.definition(), 11);
        subject.set_joint_count(7);
        assert_eq!(subject.joint_count(), 7);
        assert!(subject.description().contains("ARSkeleton"));

        let mut other = ARSkeletonDefinition::new();
        assert_eq!(other.joint_count(), 0);
        assert_eq!(other.joint_names(), 0);
        assert_eq!(other.parent_indices(), 0);
        other.set_joint_count(7);
        assert_eq!(other.joint_count(), 7);
        other.set_joint_names(21);
        assert_eq!(other.joint_names(), 21);
        other.set_parent_indices(31);
        assert_eq!(other.parent_indices(), 31);
        assert!(other.description().contains("ARSkeletonDefinition"));
    }

    #[test]
    fn tracked_raycast_and_video_format_hold_real_values() {
        let mut subject = ARTrackedRaycast::new();
        assert_eq!(subject.tracking(), false);
        assert_eq!(subject.update_handler(), 0);
        subject.set_tracking(true);
        assert_eq!(subject.tracking(), true);
        subject.set_update_handler(21);
        assert_eq!(subject.update_handler(), 21);
        assert!(subject.is_tracking());
        subject.stop_tracking();
        assert!(!subject.tracking());
        assert!(subject.description().contains("ARTrackedRaycast"));

        let mut other = ARVideoFormat::new();
        assert_eq!(other.capture_device_position(), 0);
        assert_eq!(other.capture_device_type(), 0);
        assert_eq!(other.frames_per_second(), 0);
        assert_eq!(other.image_resolution(), [0.0; 2]);
        assert_eq!(other.recommended_for_high_resolution_frame_capturing(), false);
        assert_eq!(other.video_hdr_supported(), false);
        other.set_capture_device_position(7);
        assert_eq!(other.capture_device_position(), 7);
        other.set_capture_device_type(7);
        assert_eq!(other.capture_device_type(), 7);
        other.set_frames_per_second(7);
        assert_eq!(other.frames_per_second(), 7);
        other.set_image_resolution([1920.0, 1080.0]);
        assert_eq!(other.image_resolution(), [1920.0, 1080.0]);
        other.set_recommended_for_high_resolution_frame_capturing(true);
        assert_eq!(other.recommended_for_high_resolution_frame_capturing(), true);
        other.set_video_hdr_supported(true);
        assert_eq!(other.video_hdr_supported(), true);
        assert!(other.is_recommended_for_high_resolution_frame_capturing());
        assert!(other.is_video_hdr_supported());
        assert!(other.description().contains("ARVideoFormat"));
    }

}
