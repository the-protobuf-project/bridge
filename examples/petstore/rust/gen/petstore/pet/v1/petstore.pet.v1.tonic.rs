// @generated
/// Generated client implementations.
pub mod pet_service_client {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    use tonic::codegen::http::Uri;
    #[derive(Debug, Clone)]
    pub struct PetServiceClient<T> {
        inner: tonic::client::Grpc<T>,
    }
    impl PetServiceClient<tonic::transport::Channel> {
        /// Attempt to create a new client by connecting to a given endpoint.
        pub async fn connect<D>(dst: D) -> Result<Self, tonic::transport::Error>
        where
            D: TryInto<tonic::transport::Endpoint>,
            D::Error: Into<StdError>,
        {
            let conn = tonic::transport::Endpoint::new(dst)?.connect().await?;
            Ok(Self::new(conn))
        }
    }
    impl<T> PetServiceClient<T>
    where
        T: tonic::client::GrpcService<tonic::body::Body>,
        T::Error: Into<StdError>,
        T::ResponseBody: Body<Data = Bytes> + std::marker::Send + 'static,
        <T::ResponseBody as Body>::Error: Into<StdError> + std::marker::Send,
    {
        pub fn new(inner: T) -> Self {
            let inner = tonic::client::Grpc::new(inner);
            Self { inner }
        }
        pub fn with_origin(inner: T, origin: Uri) -> Self {
            let inner = tonic::client::Grpc::with_origin(inner, origin);
            Self { inner }
        }
        pub fn with_interceptor<F>(
            inner: T,
            interceptor: F,
        ) -> PetServiceClient<InterceptedService<T, F>>
        where
            F: tonic::service::Interceptor,
            T::ResponseBody: Default,
            T: tonic::codegen::Service<
                http::Request<tonic::body::Body>,
                Response = http::Response<
                    <T as tonic::client::GrpcService<tonic::body::Body>>::ResponseBody,
                >,
            >,
            <T as tonic::codegen::Service<
                http::Request<tonic::body::Body>,
            >>::Error: Into<StdError> + std::marker::Send + std::marker::Sync,
        {
            PetServiceClient::new(InterceptedService::new(inner, interceptor))
        }
        /// Compress requests with the given encoding.
        ///
        /// This requires the server to support it otherwise it might respond with an
        /// error.
        #[must_use]
        pub fn send_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.inner = self.inner.send_compressed(encoding);
            self
        }
        /// Enable decompressing responses.
        #[must_use]
        pub fn accept_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.inner = self.inner.accept_compressed(encoding);
            self
        }
        /// Limits the maximum size of a decoded message.
        ///
        /// Default: `4MB`
        #[must_use]
        pub fn max_decoding_message_size(mut self, limit: usize) -> Self {
            self.inner = self.inner.max_decoding_message_size(limit);
            self
        }
        /// Limits the maximum size of an encoded message.
        ///
        /// Default: `usize::MAX`
        #[must_use]
        pub fn max_encoding_message_size(mut self, limit: usize) -> Self {
            self.inner = self.inner.max_encoding_message_size(limit);
            self
        }
        pub async fn modify_pet(
            &mut self,
            request: impl tonic::IntoRequest<super::ModifyPetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ModifyPetResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/petstore.pet.v1.PetService/ModifyPet",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("petstore.pet.v1.PetService", "ModifyPet"));
            self.inner.unary(req, path, codec).await
        }
        /** Add a new pet to the store.

 Source: POST /pet (addPet).
*/
        pub async fn add_pet(
            &mut self,
            request: impl tonic::IntoRequest<super::AddPetRequest>,
        ) -> std::result::Result<tonic::Response<super::AddPetResponse>, tonic::Status> {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/petstore.pet.v1.PetService/AddPet",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("petstore.pet.v1.PetService", "AddPet"));
            self.inner.unary(req, path, codec).await
        }
        /** Finds Pets by status.

 Multiple status values can be provided with comma separated strings.

 Source: GET /pet/findByStatus (findPetsByStatus).
*/
        pub async fn find_pets_status(
            &mut self,
            request: impl tonic::IntoRequest<super::FindPetsStatusRequest>,
        ) -> std::result::Result<
            tonic::Response<super::FindPetsStatusResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/petstore.pet.v1.PetService/FindPetsStatus",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("petstore.pet.v1.PetService", "FindPetsStatus"));
            self.inner.unary(req, path, codec).await
        }
        /** Finds Pets by tags.

 Multiple tags can be provided with comma separated strings. Use tag1, tag2, tag3
 for testing.

 Source: GET /pet/findByTags (findPetsByTags).
*/
        pub async fn find_pets_tags(
            &mut self,
            request: impl tonic::IntoRequest<super::FindPetsTagsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::FindPetsTagsResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/petstore.pet.v1.PetService/FindPetsTags",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("petstore.pet.v1.PetService", "FindPetsTags"));
            self.inner.unary(req, path, codec).await
        }
        /** Find pet by ID.

 Returns a single pet.

 Source: GET /pet/{petId} (getPetById).
*/
        pub async fn find_pet_id(
            &mut self,
            request: impl tonic::IntoRequest<super::FindPetIdRequest>,
        ) -> std::result::Result<
            tonic::Response<super::FindPetIdResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/petstore.pet.v1.PetService/FindPetId",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("petstore.pet.v1.PetService", "FindPetId"));
            self.inner.unary(req, path, codec).await
        }
        /** Updates a pet in the store with form data.

 Updates a pet resource based on the form data.

 Source: POST /pet/{petId} (updatePetWithForm).
*/
        pub async fn modify_pet_form(
            &mut self,
            request: impl tonic::IntoRequest<super::ModifyPetFormRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ModifyPetFormResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/petstore.pet.v1.PetService/ModifyPetForm",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("petstore.pet.v1.PetService", "ModifyPetForm"));
            self.inner.unary(req, path, codec).await
        }
        /** Deletes a pet.

 Delete a pet.

 Source: DELETE /pet/{petId} (deletePet).
*/
        pub async fn remove_pet(
            &mut self,
            request: impl tonic::IntoRequest<super::RemovePetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RemovePetResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/petstore.pet.v1.PetService/RemovePet",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("petstore.pet.v1.PetService", "RemovePet"));
            self.inner.unary(req, path, codec).await
        }
        /** Uploads an image.

 Upload image of the pet.

 Source: POST /pet/{petId}/uploadImage (uploadFile).
*/
        pub async fn upload_file(
            &mut self,
            request: impl tonic::IntoRequest<super::UploadFileRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UploadFileResponse>,
            tonic::Status,
        > {
            self.inner
                .ready()
                .await
                .map_err(|e| {
                    tonic::Status::unknown(
                        format!("Service was not ready: {}", e.into()),
                    )
                })?;
            let codec = tonic_prost::ProstCodec::default();
            let path = http::uri::PathAndQuery::from_static(
                "/petstore.pet.v1.PetService/UploadFile",
            );
            let mut req = request.into_request();
            req.extensions_mut()
                .insert(GrpcMethod::new("petstore.pet.v1.PetService", "UploadFile"));
            self.inner.unary(req, path, codec).await
        }
    }
}
/// Generated server implementations.
pub mod pet_service_server {
    #![allow(
        unused_variables,
        dead_code,
        missing_docs,
        clippy::wildcard_imports,
        clippy::let_unit_value,
    )]
    use tonic::codegen::*;
    /// Generated trait containing gRPC methods that should be implemented for use with PetServiceServer.
    #[async_trait]
    pub trait PetService: std::marker::Send + std::marker::Sync + 'static {
        async fn modify_pet(
            &self,
            request: tonic::Request<super::ModifyPetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ModifyPetResponse>,
            tonic::Status,
        >;
        /** Add a new pet to the store.

 Source: POST /pet (addPet).
*/
        async fn add_pet(
            &self,
            request: tonic::Request<super::AddPetRequest>,
        ) -> std::result::Result<tonic::Response<super::AddPetResponse>, tonic::Status>;
        /** Finds Pets by status.

 Multiple status values can be provided with comma separated strings.

 Source: GET /pet/findByStatus (findPetsByStatus).
*/
        async fn find_pets_status(
            &self,
            request: tonic::Request<super::FindPetsStatusRequest>,
        ) -> std::result::Result<
            tonic::Response<super::FindPetsStatusResponse>,
            tonic::Status,
        >;
        /** Finds Pets by tags.

 Multiple tags can be provided with comma separated strings. Use tag1, tag2, tag3
 for testing.

 Source: GET /pet/findByTags (findPetsByTags).
*/
        async fn find_pets_tags(
            &self,
            request: tonic::Request<super::FindPetsTagsRequest>,
        ) -> std::result::Result<
            tonic::Response<super::FindPetsTagsResponse>,
            tonic::Status,
        >;
        /** Find pet by ID.

 Returns a single pet.

 Source: GET /pet/{petId} (getPetById).
*/
        async fn find_pet_id(
            &self,
            request: tonic::Request<super::FindPetIdRequest>,
        ) -> std::result::Result<
            tonic::Response<super::FindPetIdResponse>,
            tonic::Status,
        >;
        /** Updates a pet in the store with form data.

 Updates a pet resource based on the form data.

 Source: POST /pet/{petId} (updatePetWithForm).
*/
        async fn modify_pet_form(
            &self,
            request: tonic::Request<super::ModifyPetFormRequest>,
        ) -> std::result::Result<
            tonic::Response<super::ModifyPetFormResponse>,
            tonic::Status,
        >;
        /** Deletes a pet.

 Delete a pet.

 Source: DELETE /pet/{petId} (deletePet).
*/
        async fn remove_pet(
            &self,
            request: tonic::Request<super::RemovePetRequest>,
        ) -> std::result::Result<
            tonic::Response<super::RemovePetResponse>,
            tonic::Status,
        >;
        /** Uploads an image.

 Upload image of the pet.

 Source: POST /pet/{petId}/uploadImage (uploadFile).
*/
        async fn upload_file(
            &self,
            request: tonic::Request<super::UploadFileRequest>,
        ) -> std::result::Result<
            tonic::Response<super::UploadFileResponse>,
            tonic::Status,
        >;
    }
    #[derive(Debug)]
    pub struct PetServiceServer<T> {
        inner: Arc<T>,
        accept_compression_encodings: EnabledCompressionEncodings,
        send_compression_encodings: EnabledCompressionEncodings,
        max_decoding_message_size: Option<usize>,
        max_encoding_message_size: Option<usize>,
    }
    impl<T> PetServiceServer<T> {
        pub fn new(inner: T) -> Self {
            Self::from_arc(Arc::new(inner))
        }
        pub fn from_arc(inner: Arc<T>) -> Self {
            Self {
                inner,
                accept_compression_encodings: Default::default(),
                send_compression_encodings: Default::default(),
                max_decoding_message_size: None,
                max_encoding_message_size: None,
            }
        }
        pub fn with_interceptor<F>(
            inner: T,
            interceptor: F,
        ) -> InterceptedService<Self, F>
        where
            F: tonic::service::Interceptor,
        {
            InterceptedService::new(Self::new(inner), interceptor)
        }
        /// Enable decompressing requests with the given encoding.
        #[must_use]
        pub fn accept_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.accept_compression_encodings.enable(encoding);
            self
        }
        /// Compress responses with the given encoding, if the client supports it.
        #[must_use]
        pub fn send_compressed(mut self, encoding: CompressionEncoding) -> Self {
            self.send_compression_encodings.enable(encoding);
            self
        }
        /// Limits the maximum size of a decoded message.
        ///
        /// Default: `4MB`
        #[must_use]
        pub fn max_decoding_message_size(mut self, limit: usize) -> Self {
            self.max_decoding_message_size = Some(limit);
            self
        }
        /// Limits the maximum size of an encoded message.
        ///
        /// Default: `usize::MAX`
        #[must_use]
        pub fn max_encoding_message_size(mut self, limit: usize) -> Self {
            self.max_encoding_message_size = Some(limit);
            self
        }
    }
    impl<T, B> tonic::codegen::Service<http::Request<B>> for PetServiceServer<T>
    where
        T: PetService,
        B: Body + std::marker::Send + 'static,
        B::Error: Into<StdError> + std::marker::Send + 'static,
    {
        type Response = http::Response<tonic::body::Body>;
        type Error = std::convert::Infallible;
        type Future = BoxFuture<Self::Response, Self::Error>;
        fn poll_ready(
            &mut self,
            _cx: &mut Context<'_>,
        ) -> Poll<std::result::Result<(), Self::Error>> {
            Poll::Ready(Ok(()))
        }
        fn call(&mut self, req: http::Request<B>) -> Self::Future {
            match req.uri().path() {
                "/petstore.pet.v1.PetService/ModifyPet" => {
                    #[allow(non_camel_case_types)]
                    struct ModifyPetSvc<T: PetService>(pub Arc<T>);
                    impl<
                        T: PetService,
                    > tonic::server::UnaryService<super::ModifyPetRequest>
                    for ModifyPetSvc<T> {
                        type Response = super::ModifyPetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ModifyPetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PetService>::modify_pet(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ModifyPetSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/petstore.pet.v1.PetService/AddPet" => {
                    #[allow(non_camel_case_types)]
                    struct AddPetSvc<T: PetService>(pub Arc<T>);
                    impl<T: PetService> tonic::server::UnaryService<super::AddPetRequest>
                    for AddPetSvc<T> {
                        type Response = super::AddPetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::AddPetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PetService>::add_pet(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = AddPetSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/petstore.pet.v1.PetService/FindPetsStatus" => {
                    #[allow(non_camel_case_types)]
                    struct FindPetsStatusSvc<T: PetService>(pub Arc<T>);
                    impl<
                        T: PetService,
                    > tonic::server::UnaryService<super::FindPetsStatusRequest>
                    for FindPetsStatusSvc<T> {
                        type Response = super::FindPetsStatusResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::FindPetsStatusRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PetService>::find_pets_status(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = FindPetsStatusSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/petstore.pet.v1.PetService/FindPetsTags" => {
                    #[allow(non_camel_case_types)]
                    struct FindPetsTagsSvc<T: PetService>(pub Arc<T>);
                    impl<
                        T: PetService,
                    > tonic::server::UnaryService<super::FindPetsTagsRequest>
                    for FindPetsTagsSvc<T> {
                        type Response = super::FindPetsTagsResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::FindPetsTagsRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PetService>::find_pets_tags(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = FindPetsTagsSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/petstore.pet.v1.PetService/FindPetId" => {
                    #[allow(non_camel_case_types)]
                    struct FindPetIdSvc<T: PetService>(pub Arc<T>);
                    impl<
                        T: PetService,
                    > tonic::server::UnaryService<super::FindPetIdRequest>
                    for FindPetIdSvc<T> {
                        type Response = super::FindPetIdResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::FindPetIdRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PetService>::find_pet_id(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = FindPetIdSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/petstore.pet.v1.PetService/ModifyPetForm" => {
                    #[allow(non_camel_case_types)]
                    struct ModifyPetFormSvc<T: PetService>(pub Arc<T>);
                    impl<
                        T: PetService,
                    > tonic::server::UnaryService<super::ModifyPetFormRequest>
                    for ModifyPetFormSvc<T> {
                        type Response = super::ModifyPetFormResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::ModifyPetFormRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PetService>::modify_pet_form(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = ModifyPetFormSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/petstore.pet.v1.PetService/RemovePet" => {
                    #[allow(non_camel_case_types)]
                    struct RemovePetSvc<T: PetService>(pub Arc<T>);
                    impl<
                        T: PetService,
                    > tonic::server::UnaryService<super::RemovePetRequest>
                    for RemovePetSvc<T> {
                        type Response = super::RemovePetResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::RemovePetRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PetService>::remove_pet(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = RemovePetSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                "/petstore.pet.v1.PetService/UploadFile" => {
                    #[allow(non_camel_case_types)]
                    struct UploadFileSvc<T: PetService>(pub Arc<T>);
                    impl<
                        T: PetService,
                    > tonic::server::UnaryService<super::UploadFileRequest>
                    for UploadFileSvc<T> {
                        type Response = super::UploadFileResponse;
                        type Future = BoxFuture<
                            tonic::Response<Self::Response>,
                            tonic::Status,
                        >;
                        fn call(
                            &mut self,
                            request: tonic::Request<super::UploadFileRequest>,
                        ) -> Self::Future {
                            let inner = Arc::clone(&self.0);
                            let fut = async move {
                                <T as PetService>::upload_file(&inner, request).await
                            };
                            Box::pin(fut)
                        }
                    }
                    let accept_compression_encodings = self.accept_compression_encodings;
                    let send_compression_encodings = self.send_compression_encodings;
                    let max_decoding_message_size = self.max_decoding_message_size;
                    let max_encoding_message_size = self.max_encoding_message_size;
                    let inner = self.inner.clone();
                    let fut = async move {
                        let method = UploadFileSvc(inner);
                        let codec = tonic_prost::ProstCodec::default();
                        let mut grpc = tonic::server::Grpc::new(codec)
                            .apply_compression_config(
                                accept_compression_encodings,
                                send_compression_encodings,
                            )
                            .apply_max_message_size_config(
                                max_decoding_message_size,
                                max_encoding_message_size,
                            );
                        let res = grpc.unary(method, req).await;
                        Ok(res)
                    };
                    Box::pin(fut)
                }
                _ => {
                    Box::pin(async move {
                        let mut response = http::Response::new(
                            tonic::body::Body::default(),
                        );
                        let headers = response.headers_mut();
                        headers
                            .insert(
                                tonic::Status::GRPC_STATUS,
                                (tonic::Code::Unimplemented as i32).into(),
                            );
                        headers
                            .insert(
                                http::header::CONTENT_TYPE,
                                tonic::metadata::GRPC_CONTENT_TYPE,
                            );
                        Ok(response)
                    })
                }
            }
        }
    }
    impl<T> Clone for PetServiceServer<T> {
        fn clone(&self) -> Self {
            let inner = self.inner.clone();
            Self {
                inner,
                accept_compression_encodings: self.accept_compression_encodings,
                send_compression_encodings: self.send_compression_encodings,
                max_decoding_message_size: self.max_decoding_message_size,
                max_encoding_message_size: self.max_encoding_message_size,
            }
        }
    }
    /// Generated gRPC service name
    pub const SERVICE_NAME: &str = "petstore.pet.v1.PetService";
    impl<T> tonic::server::NamedService for PetServiceServer<T> {
        const NAME: &'static str = SERVICE_NAME;
    }
}
